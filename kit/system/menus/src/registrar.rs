//! `com.canonical.AppMenu.Registrar`: where Qt 5 and Electron say that a window has a menu, with the
//! path of its object on their connection. The number they give is their own count of windows and
//! names none here, so an entry is tied to a window by the program that made it (lib.rs).
//!
//! Everybody on the bus can call it, sandboxed apps too. So each caller has its own entries and
//! touches no other's, and nobody is told of them: `GetMenus` and `GetMenuForWindow` are refused, and
//! the two signals are never sent.
//!
//! **What a program can take up** is counted by the program, whatever its connections: the app for one
//! in a sandbox, else the process. Which one it is the bus is asked once for each connection, and that is
//! remembered until the connection goes, also of one that found no room. Its calls wait for that answer
//! and hold up nobody else's. A call is answered once it is certain whether it counts: one that found
//! no room gets an error, and can try again when its program has given up a place.
//!
//! The calls are taken from the connection's own stream and not by the bus library's interfaces,
//! which hand each to a task of its own and so out of order, or make every call wait for the one before.
use std::collections::BTreeMap;

use serde_json::{Value as Json, json};
use zbus::message::{Flags, Message};
use zbus::zvariant::ObjectPath;
use zbus::{DBusError, fdo::Error};

use crate::whose::Who;

pub const NAME: &str = "com.canonical.AppMenu.Registrar";
pub const PATH: &str = "/com/canonical/AppMenu/Registrar";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// The connections with a menu, in all and of one program, and the menus of one.
const PLACES: usize = 256;
const PLACES_A_PROGRAM: usize = 8;
const MENUS: usize = 32;
/// The connections that are remembered, in all and of one program.
const NAMES: usize = 4096;
const NAMES_A_PROGRAM: usize = 64;
/// The calls of a connection that wait until it is known whose it is: as many as the shell may have
/// kept of one.
const CALLS: usize = MENUS;
/// The longest path that is taken, and the longest call that is looked at.
const PATH_MAX: usize = 255;
const CALL_MAX: usize = 1024;

/// A connection says that a window of its has a menu there, or none any more.
pub struct Call {
    pub name: String,
    pub window: u32,
    pub path: Option<String>,
    /// The call to answer; none for what the shell kept.
    asked: Option<Message>,
}

impl Call {
    /// What the shell gives back: `{"window":1,"path":"/menu/1"}` of the connection `name`.
    pub fn kept(name: &str, of: &Json) -> Option<Call> {
        let window = of["window"].as_u64().and_then(|n| u32::try_from(n).ok())?;
        let path = of["path"].as_str().filter(|path| is_path(path) && ObjectPath::try_from(*path).is_ok())?;
        name.starts_with(':').then(|| Call { name: name.to_string(), window, path: Some(path.to_string()), asked: None })
    }

    /// A call that came to the connection, or what it is answered at once.
    pub fn read(message: Message) -> Result<Call, Option<Message>> {
        let refused = |why: Error| Err(answer(&message, Err(why)));
        let header = message.header();
        let word = |of: Option<&str>| of.unwrap_or_default().to_string();
        let interface = word(header.interface().map(|i| i.as_str()));
        let method = word(header.member().map(|m| m.as_str()));
        let is_ours = header.path().is_some_and(|path| path.as_str() == PATH);
        // (GLib's programs ask for an object's properties first.)
        if is_ours && interface == PROPERTIES && method == "GetAll" {
            let none = std::collections::HashMap::<String, zbus::zvariant::Value<'_>>::new();
            return Err(Message::method_return(&header).and_then(|reply| reply.build(&none)).ok().filter(|_| is_answered(&message)));
        }
        if !is_ours || !(interface == NAME || interface.is_empty()) {
            return refused(Error::UnknownMethod("no such method here".into()));
        }
        // (Before anything of it is kept.)
        if message.data().len() > CALL_MAX {
            return refused(Error::LimitsExceeded("too long".into()));
        }
        let Some(name) = header.sender().map(|name| name.to_string()) else { return refused(Error::AccessDenied("no sender".into())) };
        let body = message.body();
        let (window, path) = match method.as_str() {
            "RegisterWindow" => match body.deserialize::<(u32, ObjectPath<'_>)>() {
                Ok((window, path)) if is_path(&path) => (window, Some(path.to_string())),
                _ => return refused(Error::InvalidArgs("a window's number and a path of at most 255 bytes".into())),
            },
            "UnregisterWindow" => match body.deserialize::<u32>() {
                Ok(window) => (window, None),
                Err(_) => return refused(Error::InvalidArgs("a window's number".into())),
            },
            "GetMenuForWindow" | "GetMenus" => return refused(Error::AccessDenied("told to nobody".into())),
            _ => return refused(Error::UnknownMethod("no such method here".into())),
        };
        drop((header, body));
        Ok(Call { name, window, path, asked: Some(message) })
    }

    fn answered(self, how: Result<(), Error>, answers: &mut Vec<Message>) {
        answers.extend(self.asked.and_then(|asked| answer(&asked, how)));
    }
}

fn is_answered(call: &Message) -> bool {
    !call.primary_header().flags().contains(Flags::NoReplyExpected)
}

fn answer(call: &Message, how: Result<(), Error>) -> Option<Message> {
    let header = call.header();
    let reply = || match how {
        Ok(()) => Message::method_return(&header)?.build(&()),
        Err(why) => why.create_reply(&header),
    };
    is_answered(call).then(reply)?.ok()
}

/// Whether it is short enough to keep. (The bus sees to its form.)
fn is_path(path: &str) -> bool {
    path.len() <= PATH_MAX
}

/// A connection.
enum Named {
    /// The bus is asked whose it is, and its calls wait, in order.
    Asked(Vec<Call>),
    /// Its menus, none for one that found no room, or gave them back.
    Known { who: Who, menus: BTreeMap<u32, String> },
}

/// What a change led to.
#[derive(Default)]
pub struct Then {
    pub answers: Vec<Message>,
    /// The bus is to be asked whose connection this is.
    pub ask: Option<String>,
    /// The menus of this connection are others than before.
    pub changed: Option<String>,
}

/// What is registered, by the connection's name.
#[derive(Default)]
pub struct Entries(BTreeMap<String, Named>);

impl Entries {
    pub fn call(&mut self, call: Call) -> Then {
        let mut then = Then::default();
        let has_room = self.0.len() < NAMES;
        match self.0.get_mut(&call.name) {
            Some(Named::Asked(calls)) if calls.len() < CALLS => calls.push(call),
            Some(Named::Known { .. }) => {
                let name = call.name.clone();
                then.changed = self.takes(call, &mut then.answers).then_some(name);
            }
            None if call.path.is_none() => call.answered(Ok(()), &mut then.answers),
            None if has_room => {
                then.ask = Some(call.name.clone());
                self.0.insert(call.name.clone(), Named::Asked(vec![call]));
            }
            _ => call.answered(Err(no_room()), &mut then.answers),
        }
        then
    }

    /// The bus has said whose connection it is, or could not.
    pub fn known(&mut self, name: &str, who: Option<Who>) -> Then {
        let mut then = Then::default();
        // (Gone meanwhile: its calls are nobody's any more.)
        if !matches!(self.0.get(name), Some(Named::Asked(_))) {
            return then;
        }
        let Some(Named::Asked(calls)) = self.0.remove(name) else { return then };
        let Some(who) = who.filter(|who| who.is_same_program(who)) else {
            calls.into_iter().for_each(|call| call.answered(Err(Error::AccessDenied("not known who asks".into())), &mut then.answers));
            return then;
        };
        if self.whos().filter(|(other, _)| other.is_same_program(&who)).count() >= NAMES_A_PROGRAM {
            calls.into_iter().for_each(|call| call.answered(Err(no_room()), &mut then.answers));
            return then;
        }
        self.0.insert(name.to_string(), Named::Known { who, menus: BTreeMap::new() });
        let mut is_changed = false;
        for call in calls {
            is_changed |= self.takes(call, &mut then.answers);
        }
        then.changed = is_changed.then(|| name.to_string());
        then
    }

    /// A call of a connection that is known: whether its menus are others now.
    fn takes(&mut self, call: Call, answers: &mut Vec<Message>) -> bool {
        let has_place = self.has_place(&call.name);
        let Some(Named::Known { menus, .. }) = self.0.get_mut(&call.name) else { return false };
        let Some(path) = &call.path else {
            let was_there = menus.remove(&call.window).is_some();
            call.answered(Ok(()), answers);
            return was_there;
        };
        if !has_place || menus.len() >= MENUS && !menus.contains_key(&call.window) {
            call.answered(Err(no_room()), answers);
            return false;
        }
        let is_changed = menus.insert(call.window, path.clone()).as_ref() != Some(path);
        call.answered(Ok(()), answers);
        is_changed
    }

    /// Whether this connection has a menu already, or its program may have one on one connection more.
    fn has_place(&self, name: &str) -> bool {
        let Some(Named::Known { who, menus }) = self.0.get(name) else { return false };
        let taken = || self.whos().filter(|(_, menus)| !menus.is_empty());
        !menus.is_empty() || taken().count() < PLACES && taken().filter(|(other, _)| other.is_same_program(who)).count() < PLACES_A_PROGRAM
    }

    fn whos(&self) -> impl Iterator<Item = (&Who, &BTreeMap<u32, String>)> {
        self.0.values().filter_map(|named| match named {
            Named::Known { who, menus } => Some((who, menus)),
            Named::Asked(_) => None,
        })
    }

    /// The connection has gone from the bus: whether it had menus. A name of its kind is never given
    /// again.
    pub fn gone(&mut self, name: &str) -> bool {
        matches!(self.0.remove(name), Some(Named::Known { menus, .. }) if !menus.is_empty())
    }

    /// Whose connection it is, if that is known.
    pub fn who(&self, name: &str) -> Option<&Who> {
        match self.0.get(name)? {
            Named::Known { who, .. } => Some(who),
            Named::Asked(_) => None,
        }
    }

    /// The menus of every connection of the program looked for: each its name and path.
    pub fn of(&self, is_it: impl Fn(&Who) -> bool) -> Vec<(&str, &str)> {
        let mut of = Vec::new();
        for (name, named) in &self.0 {
            if let Named::Known { who, menus } = named
                && !menus.is_empty()
                && is_it(who)
            {
                of.extend(menus.values().map(|path| (name.as_str(), path.as_str())));
            }
        }
        of
    }

    pub fn has_menus(&self, name: &str) -> bool {
        matches!(self.0.get(name), Some(Named::Known { menus, .. }) if !menus.is_empty())
    }

    pub fn has(&self, name: &str, path: &str) -> bool {
        matches!(self.0.get(name), Some(Named::Known { menus, .. }) if menus.values().any(|p| p == path))
    }

    /// A connection's menus, for the shell to keep and to give back to a program started after this
    /// one: apps register once. A line of its own for each, which always fits what is read.
    pub fn told(&self, name: &str) -> Json {
        let menus: Vec<Json> = match self.0.get(name) {
            Some(Named::Known { menus, .. }) => menus.iter().map(|(window, path)| json!({ "window": window, "path": path })).collect(),
            _ => Vec::new(),
        };
        json!({ "registered": { "name": name, "menus": menus } })
    }
}

fn no_room() -> Error {
    Error::LimitsExceeded("too many menus of this program".into())
}

#[cfg(test)]
mod tests {
    use zbus::message::Type;

    use super::*;

    fn who(app: &str) -> Option<Who> {
        Some(Who { number: Some(7), sandbox: Some((app.to_string(), "1".to_string())) })
    }

    fn call(name: &str, method: &str, window: u32, path: &str) -> Call {
        let call = Message::method_call(PATH, method).unwrap().sender(name).unwrap().interface(NAME).unwrap();
        let call = if path.is_empty() { call.build(&(window,)) } else { call.build(&(window, ObjectPath::try_from(path).unwrap())) };
        Call::read(call.unwrap()).ok().unwrap()
    }

    fn register(name: &str, window: u32) -> Call {
        call(name, "RegisterWindow", window, "/menu/1")
    }

    /// Of each answer, whether it is a yes.
    fn yes(then: &Then) -> Vec<bool> {
        then.answers.iter().map(|m| m.message_type() == Type::MethodReturn).collect()
    }

    /// A connection registers its first window, and the bus says whose it is.
    fn comes(entries: &mut Entries, name: &str, app: &str) -> Then {
        assert_eq!(entries.call(register(name, 1)).ask.as_deref(), Some(name));
        entries.known(name, who(app))
    }

    #[test]
    fn a_call_is_answered_once_it_is_certain_that_it_counts() {
        let mut entries = Entries::default();
        let then = entries.call(register(":1.1", 1));
        assert!(then.ask.as_deref() == Some(":1.1") && then.answers.is_empty() && then.changed.is_none());
        let then = entries.call(call(":1.1", "RegisterWindow", 2, "/menu/2"));
        assert!(then.ask.is_none() && then.answers.is_empty(), "the bus is asked once");
        assert!(entries.call(call(":1.1", "UnregisterWindow", 1, "")).answers.is_empty());
        let then = entries.known(":1.1", who("a.b.C"));
        assert_eq!((yes(&then), then.changed.as_deref()), (vec![true; 3], Some(":1.1")));
        assert_eq!(entries.of(|_| true), [(":1.1", "/menu/2")], "in the order they came");
        for window in 10..10 + MENUS as u32 + 3 {
            let is_in = (window as usize) < 10 + MENUS - 1;
            assert_eq!(yes(&entries.call(register(":1.1", window))), [is_in], "{window}");
        }
        // Nobody can say whose it is.
        assert!(entries.call(register(":1.2", 1)).ask.is_some());
        assert_eq!(yes(&entries.known(":1.2", None)), [false]);
        // It went while the bus was asked.
        assert!(entries.call(register(":1.3", 1)).ask.is_some() && !entries.gone(":1.3"));
        assert!(entries.known(":1.3", who("a.b.C")).answers.is_empty() && entries.who(":1.3").is_none());
        assert_eq!(yes(&entries.call(call(":1.4", "UnregisterWindow", 1, ""))), [true], "there was nothing to give back");
    }

    #[test]
    fn a_program_has_so_many_places_and_keeps_nobody_out() {
        let mut entries = Entries::default();
        for n in 0..200 {
            let name = format!(":1.{n}");
            let then = comes(&mut entries, &name, "a.b.Bad");
            assert_eq!(yes(&then), [n < PLACES_A_PROGRAM], "{name}");
            if n < NAMES_A_PROGRAM {
                // One that found no room is known, and the bus is not asked again.
                let then = entries.call(register(&name, 1));
                assert!(then.ask.is_none() && yes(&then) == [n < PLACES_A_PROGRAM], "{name}");
            }
        }
        assert_eq!(entries.0.len(), NAMES_A_PROGRAM);
        assert_eq!(yes(&comes(&mut entries, ":2.1", "a.b.Good")), [true]);
        // A place comes free, and one that had none gets it.
        assert!(entries.call(call(":1.0", "UnregisterWindow", 1, "")).changed.is_some());
        assert_eq!(yes(&entries.call(register(":1.20", 1))), [true]);
        assert_eq!(yes(&entries.call(register(":1.0", 1))), [false]);
        assert!(entries.gone(":1.20"));
        assert_eq!(yes(&entries.call(register(":1.0", 1))), [true]);
    }

    #[test]
    fn what_waits_for_the_bus_has_a_bound() {
        let mut entries = Entries::default();
        for n in 0..CALLS + 5 {
            let then = entries.call(register(":1.1", n as u32));
            assert_eq!(yes(&then), if n < CALLS { vec![] } else { vec![false] }, "{n}");
        }
        for n in 0..NAMES + 5 {
            let then = entries.call(register(&format!(":2.{n}"), 1));
            assert_eq!(then.ask.is_some(), n < NAMES - 1, "{n}");
        }
    }

    #[test]
    fn the_largest_line_fits_what_is_read() {
        let mut entries = Entries::default();
        comes(&mut entries, ":1.1", "a.b.C");
        let path = format!("/{}", "x".repeat(PATH_MAX - 1));
        for n in 0..MENUS as u32 {
            entries.call(call(":1.1", "RegisterWindow", u32::MAX - n, &path));
        }
        let line = entries.told(":1.1");
        assert!(line.to_string().len() < 16 * 1024);
        let name = line["registered"]["name"].as_str().unwrap();
        let back: Vec<Call> = line["registered"]["menus"].as_array().unwrap().iter().filter_map(|of| Call::kept(name, of)).collect();
        assert_eq!(back.len(), MENUS);
        assert_eq!(entries.told(":1.9"), json!({ "registered": { "name": ":1.9", "menus": [] } }));
        for no in [json!({ "window": 1 }), json!({ "window": -1, "path": "/a" }), json!({ "window": 1, "path": "no path" }), json!(5)] {
            assert!(Call::kept(":1.1", &no).is_none(), "{no}");
        }
        assert!(Call::kept("a.b.C", &json!({ "window": 1, "path": "/a" })).is_none());
    }

    #[test]
    fn what_is_no_registration_is_refused_at_once() {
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
            let Err(Some(reply)) = Call::read(build(path, interface, method, body)) else { panic!("{path} {interface} {method}") };
            assert_eq!(reply.message_type(), Type::Error);
        }
        // Nobody waits for an answer: none is sent.
        let call = Message::method_call(PATH, "GetMenus").unwrap().sender(":1.1").unwrap().interface(NAME).unwrap();
        let call = call.with_flags(Flags::NoReplyExpected).unwrap().build(&()).unwrap();
        assert!(matches!(Call::read(call), Err(None)));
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
