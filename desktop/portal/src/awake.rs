//! `org.freedesktop.impl.portal.Inhibit`: an app asks to keep the screen on (docs/screen-on.md). The
//! portal's front end asks for it. This says which apps ask, and the compositor decides (D241): while
//! a window of the app is seen, shown in the menu bar, and until the person stops it.
//!
//! - **An app is told "taken" or "not taken", at once**, and nothing after that: not whether the
//!   screen is kept on, nor why not.
//! - **A request ends** with its `Close`, with the app's connection to the bus, or with the front end.
//!   The connection is followed here, by the name in the request's path. First its end is listened
//!   for, and then it is looked up once. So an app that went before its request came, or while it was
//!   on its way, is found gone.
//! - **What is remembered of an app's requests** is kept by its connection, and no other one's can push
//!   it out.
//! - **What is open outlasts this program** (`kept`): started again, it goes on with it.
//! - **Everything is in one place**, changed by one task, in the order the bus has it.
pub(crate) mod compositor;
mod kept;

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use rouge_portal::app::is_app_id;
use rouge_portal::bus::{BUS, is_from_bus, send};
use tokio::sync::{mpsc, oneshot, watch};
use zbus::message::{Flags, Type};
use zbus::zvariant::{DynamicType, ObjectPath, Value};
use zbus::{Connection, Message};

use crate::dialogs::{CHOOSER, FRONT_END, REQUEST};
use crate::{PATH, say};
use kept::Kept;

const INHIBIT: &str = "org.freedesktop.impl.portal.Inhibit";
/// Every request's path begins so. The app's name on the bus and a word of its own follow.
const REQUESTS: &str = "/org/freedesktop/portal/desktop/request/";

/// The one flag that is held: the screen stays on. Sign-out (1), switching user (2) and sleep (4) are
/// not, and an app that asks for one of them as well is not told so: there is one answer for all.
const IDLE: u32 = 8;
/// The portal's number for a question that ended without an answer.
const ENDED: u32 = 2;

const MAX_REQUESTS: usize = 1024;
/// The compositor's own number for the windows of one app.
const MAX_REQUESTS_OF_ONE: usize = 64;
/// The longest path.
const LONGEST: usize = 255;
/// The front end may send a `Close` before the request it ends. So long it counts for that.
const EARLY: Duration = Duration::from_secs(5);
/// How many paths of one connection are remembered beside its open requests, and of how many
/// connections. Of one more nothing is.
const MAX_PAST: usize = 16;
const MAX_WITH_PAST: usize = 64;

/// What the task waits for.
#[derive(Debug)]
pub enum Event {
    /// The front end calls.
    Called(Message),
    /// The front end asks the file dialogs, with this path.
    Elsewhere(String),
    /// The front end ends the request of this path, which may be another portal's.
    Closed(String),
    /// Another front end has the name: its connection's, or "" where none has it.
    FrontEnd(String),
    /// This connection to the bus has ended. With a number, it is that watch that found it gone.
    Gone(String, Option<u64>),
    /// The bus does not take the watch of this number, for this connection.
    Unwatched(String, u64),
}

/// What decides, where a message is read, whether it comes to the task: only what the front end asks,
/// and what the bus says of the connections that are followed. It has the bus's answers that are waited
/// for, by the question's number: for which connection, and which watch.
#[derive(Debug, Clone, Default)]
pub struct Gate(Arc<Mutex<HashMap<u32, (String, u64)>>>);

impl Gate {
    /// `front_end`: who that is, as of the message before.
    pub fn admit(&self, message: &Message, front_end: Option<&str>) -> Option<Event> {
        let header = message.header();
        match message.message_type() {
            Type::MethodCall => {
                let sender = header.sender()?.as_str();
                let interface = header.interface()?.as_str();
                if front_end != Some(sender) {
                    return None;
                }
                match interface {
                    INHIBIT => Some(Event::Called(message.clone())),
                    CHOOSER => request_of(message).map(Event::Elsewhere),
                    REQUEST if header.member()? == "Close" => Some(Event::Closed(header.path()?.to_string())),
                    _ => None,
                }
            }
            Type::Signal if is_from_bus(message) && header.member()? == "NameOwnerChanged" => {
                let body = message.body();
                let (name, _, owner) = body.deserialize::<(&str, &str, &str)>().ok()?;
                match name {
                    FRONT_END => Some(Event::FrontEnd(owner.into())),
                    // Whatever comes of it: who has a connection's name after a change is not who asked.
                    _ => name.starts_with(':').then(|| Event::Gone(name.into(), None)),
                }
            }
            Type::MethodReturn | Type::Error if is_from_bus(message) => {
                let (name, watch) = self.lock().remove(&header.reply_serial()?.get())?;
                if message.message_type() == Type::Error {
                    return Some(Event::Unwatched(name, watch));
                }
                // `AddMatch` is answered with nothing, and `NameHasOwner` with whether it is there.
                let is_there = message.body().deserialize::<bool>().unwrap_or(true);
                (!is_there).then_some(Event::Gone(name, Some(watch)))
            }
            _ => None,
        }
    }

    /// Said before the bus is asked this for a watch.
    fn expect(&self, question: &Message, name: &str, watch: u64) {
        self.lock().insert(question.primary_header().serial_num().get(), (name.into(), watch));
    }

    /// Its answers are not waited for any more.
    fn forget(&self, watch: u64) {
        self.lock().retain(|_, (_, of)| *of != watch);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u32, (String, u64)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The path of the request, which every call for one begins with.
fn request_of(call: &Message) -> Option<String> {
    call.body().deserialize_unchecked::<ObjectPath<'_>>().ok().map(|path| path.to_string())
}

/// What is known of one connection's requests.
#[derive(Default)]
struct Caller {
    /// The app's id, by the request's path.
    open: HashMap<String, String>,
    /// The oldest first.
    past: VecDeque<Past>,
}

/// A path that has no open request here, and whose `Close` says something.
struct Past {
    path: String,
    /// When it was closed with nothing known of it: the request may be on its way. None: it was refused,
    /// or is another portal's, and its `Close` may still come.
    closed: Option<Instant>,
}

impl Past {
    fn is_early(&self, now: Instant) -> bool {
        self.closed.is_some_and(|closed| now.saturating_duration_since(closed) < EARLY)
    }
}

/// All that is known, by connection.
#[derive(Default)]
struct Requests {
    callers: HashMap<String, Caller>,
    /// Who asks may be another one than when this was last looked at.
    has_changed: bool,
    /// The connection whose refused paths made room for another one's.
    made_room: Option<String>,
}

/// What came of a request.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Held,
    /// It was closed before it came.
    Over,
    /// It is for something else than the screen, as a browser's is while sound plays.
    Other,
    /// With the reason, for the journal.
    Refused(&'static str),
}

impl Requests {
    fn ask(&mut self, path: &str, app: &str, flags: u32, now: Instant) -> Outcome {
        let Some(name) = connection_of(path) else { return Outcome::Refused("the request's path is not the portal's") };
        let outcome = self.judge(&name, path, app, flags, now);
        if outcome == Outcome::Held {
            self.forget(&name, path);
            self.callers.entry(name).or_default().open.insert(path.into(), app.into());
            self.has_changed = true;
        } else {
            self.refuse(path, now);
        }
        outcome
    }

    fn judge(&self, name: &str, path: &str, app: &str, flags: u32, now: Instant) -> Outcome {
        let caller = self.callers.get(name);
        let is_closed = caller.is_some_and(|caller| caller.past.iter().any(|past| past.path == path && past.is_early(now)));
        // The front end sees to it that a path stands for one request, and nothing here rests on that.
        let is_open = caller.is_some_and(|caller| caller.open.contains_key(path));
        let open = || self.callers.values().flat_map(|caller| caller.open.values());
        if flags & IDLE == 0 {
            Outcome::Other
        } else if !is_app_id(app) {
            Outcome::Refused("the person could not be told which app asks")
        } else if is_closed {
            Outcome::Over
        } else if is_open || open().count() >= MAX_REQUESTS || open().filter(|of| *of == app).count() >= MAX_REQUESTS_OF_ONE {
            Outcome::Refused("too many requests at the same time")
        } else {
            Outcome::Held
        }
    }

    /// What is asked with this path is not held here, so that its `Close` ends nothing here. One that was
    /// closed before it came has had its `Close`: the next one is another request's, which may be on its
    /// way too. (That first one may have ended an earlier request, from before this program was started.
    /// This one's own then counts as early, which costs one refusal more, and only within `EARLY`.) Says
    /// whose it is, as `close` does.
    fn refuse(&mut self, path: &str, now: Instant) -> Option<String> {
        let name = connection_of(path)?;
        if self.callers.get(&name).is_none_or(|caller| !caller.open.contains_key(path)) {
            if self.forget(&name, path).is_none_or(|past| !past.is_early(now)) {
                self.remember(&name, Past { path: path.into(), closed: None }, now);
            }
            self.tidy(&name);
        }
        Some(name)
    }

    fn close(&mut self, path: &str, now: Instant) -> Option<String> {
        let name = connection_of(path)?;
        if self.callers.get_mut(&name).is_some_and(|caller| caller.open.remove(path).is_some()) {
            self.has_changed = true;
        } else if self.forget(&name, path).is_none_or(|past| past.closed.is_some()) {
            self.remember(&name, Past { path: path.into(), closed: Some(now) }, now);
        }
        self.tidy(&name);
        Some(name)
    }

    /// The connection is gone, and all of its requests with it.
    fn leave(&mut self, name: &str) {
        self.has_changed |= self.callers.remove(name).is_some_and(|caller| !caller.open.is_empty());
    }

    /// Its requests are not held any more, and it still has to close them.
    fn give_up(&mut self, name: &str, now: Instant) {
        let open = self.callers.get_mut(name).map(|caller| std::mem::take(&mut caller.open)).unwrap_or_default();
        self.has_changed |= !open.is_empty();
        for path in open.into_keys() {
            self.remember(name, Past { path, closed: None }, now);
        }
        self.tidy(name);
    }

    /// Nothing is kept of a connection of which nothing is known.
    fn tidy(&mut self, name: &str) {
        if self.callers.get(name).is_some_and(|caller| caller.open.is_empty() && caller.past.is_empty()) {
            self.callers.remove(name);
        }
    }

    fn forget(&mut self, name: &str, path: &str) -> Option<Past> {
        let past = &mut self.callers.get_mut(name)?.past;
        past.iter().position(|past| past.path == path).and_then(|place| past.remove(place))
    }

    fn remember(&mut self, name: &str, new: Past, now: Instant) {
        let is_full = |callers: &HashMap<String, Caller>| callers.values().filter(|caller| !caller.past.is_empty()).count() >= MAX_WITH_PAST;
        if self.callers.get(name).is_none_or(|caller| caller.past.is_empty()) && is_full(&self.callers) {
            // What came early and was waited for long enough makes room.
            self.callers.values_mut().for_each(|caller| caller.past.retain(|past| past.closed.is_none() || past.is_early(now)));
            self.callers.retain(|_, caller| !caller.open.is_empty() || !caller.past.is_empty());
            if is_full(&self.callers) {
                // Then what was refused does, for an early one: without it a later `Close` is only waited
                // for in vain, and without the early one a request that is over is held. First that of a
                // connection with nothing open, which may be gone where the bus does not tell.
                let refused = self.callers.iter().filter(|(_, caller)| !caller.past.is_empty() && caller.past.iter().all(|past| past.closed.is_none()));
                let least = refused.min_by_key(|(_, caller)| !caller.open.is_empty()).map(|(name, _)| name.clone());
                let Some(least) = least.filter(|_| new.closed.is_some()) else { return };
                if let Some(caller) = self.callers.get_mut(&least) {
                    caller.past.clear();
                }
                self.tidy(&least);
                self.made_room = Some(least);
            }
        }
        let past = &mut self.callers.entry(name.into()).or_default().past;
        if past.len() >= MAX_PAST {
            past.pop_front();
        }
        past.push_back(new);
    }

    /// Whether the connection's end would end something here (None if not), and whether that is an open
    /// request. What came early is forgotten in time without it.
    fn has_open(&self, name: &str) -> Option<bool> {
        let caller = self.callers.get(name)?;
        let is_open = !caller.open.is_empty();
        (is_open || caller.past.iter().any(|past| past.closed.is_none())).then_some(is_open)
    }

    /// Each one's path, and its app.
    fn open(&self) -> Vec<(&str, &str)> {
        self.callers.values().flat_map(|caller| &caller.open).map(|(path, app)| (path.as_str(), app.as_str())).collect()
    }

    fn apps(&self) -> BTreeSet<String> {
        self.callers.values().flat_map(|caller| caller.open.values()).cloned().collect()
    }
}

pub struct Awake {
    bus: Connection,
    events: mpsc::Receiver<Event>,
    gate: Gate,
    requests: Requests,
    /// The connections whose end the bus tells of, each with its watch's number. None: the bus did not
    /// take the watch.
    followed: HashMap<String, Option<u64>>,
    /// Watches so far.
    watches: u64,
    out: Vec<Message>,
    apps: watch::Sender<BTreeSet<String>>,
    said: HashMap<&'static str, Instant>,
    /// The file of what is open, until it is read as this begins.
    file: Option<PathBuf>,
    kept: Option<Kept>,
}

impl Awake {
    /// And what keeps the compositor told, which is to run beside it. `file`: where what is open is kept.
    pub fn new(bus: Connection, gate: Gate, events: mpsc::Receiver<Event>, file: Option<PathBuf>) -> (Self, impl Future<Output = String> + Send + 'static) {
        let (apps, wanted) = watch::channel(BTreeSet::new());
        let told = compositor::tell(bus.clone(), wanted);
        (Self { bus, events, gate, requests: Requests::default(), followed: HashMap::new(), watches: 0, out: Vec::new(), apps, said: HashMap::new(), file, kept: None }, told)
    }

    /// Returns only when it cannot go on, and says why. `named`: the bus gave this program its name. Until then
    /// another one may have it, and what is kept is that one's to go on with.
    pub async fn run(mut self, named: oneshot::Receiver<()>) -> String {
        if named.await.is_err() {
            return "this program has no name on the bus".into();
        }
        let mut done = self.go_on().await;
        loop {
            let failed = match done {
                Ok(()) => send(&self.bus, &mut self.out).await.err().map(|error| error.to_string()),
                Err(error) => Some(error.to_string()),
            };
            if let Some(error) = failed {
                return format!("the requests to keep the screen on ended: {error}");
            }
            let Some(event) = self.events.recv().await else { return "nothing more is heard of the bus".into() };
            done = self.take(event, Instant::now());
        }
    }

    /// With what was open as an earlier run of this program ended. What came since then waits.
    async fn go_on(&mut self) -> zbus::Result<()> {
        let (kept, open) = Kept::read(self.file.take(), &self.bus).await;
        self.kept = Some(kept);
        let now = Instant::now();
        for (path, app) in open {
            if self.requests.ask(&path, &app, IDLE, now) == Outcome::Held
                && let Some(name) = connection_of(&path)
            {
                self.follow(&name)?;
            }
        }
        // (The file says all of this already.)
        self.requests.has_changed = false;
        self.apps.send_replace(self.requests.apps());
        Ok(())
    }

    fn take(&mut self, event: Event, now: Instant) -> zbus::Result<()> {
        // Whose requests it changed.
        let changed = match event {
            Event::Called(call) => self.called(&call, now)?,
            Event::Elsewhere(path) => self.requests.refuse(&path, now),
            Event::Closed(path) => self.requests.close(&path, now),
            // Nobody could close them any more.
            Event::FrontEnd(owner) => {
                if let Some(kept) = &mut self.kept {
                    kept.follow(owner);
                }
                self.requests = Requests { has_changed: true, ..Requests::default() };
                let followed: Vec<String> = self.followed.keys().cloned().collect();
                followed.iter().try_for_each(|name| self.follow(name))?;
                None
            }
            // An answer to an earlier watch says nothing of this one.
            Event::Gone(name, watch) if watch.is_none() || self.followed.get(&name) == Some(&watch) => {
                self.requests.leave(&name);
                Some(name)
            }
            Event::Unwatched(name, watch) if self.followed.get(&name) == Some(&Some(watch)) => {
                self.log("the bus does not tell when its app goes", now);
                self.unwatch(&name, watch)?;
                self.followed.insert(name.clone(), None);
                self.requests.give_up(&name, now);
                Some(name)
            }
            Event::Gone(..) | Event::Unwatched(..) => None,
        };
        for name in [changed, self.requests.made_room.take()].into_iter().flatten() {
            self.follow(&name)?;
        }
        self.tell();
        Ok(())
    }

    /// The compositor, and the file.
    fn tell(&mut self) {
        if !std::mem::take(&mut self.requests.has_changed) {
            return;
        }
        if let Some(kept) = &mut self.kept {
            kept.write(&self.requests.open());
        }
        let apps = self.requests.apps();
        self.apps.send_if_modified(|last| {
            let is_new = *last != apps;
            *last = apps;
            is_new
        });
    }

    /// Says whose requests it changed.
    fn called(&mut self, call: &Message, now: Instant) -> zbus::Result<Option<String>> {
        let header = call.header();
        if header.path().is_none_or(|path| path != PATH) {
            return self.refuse(call, "org.freedesktop.DBus.Error.UnknownObject", "No such object").map(|()| None);
        }
        match header.member().map(|name| name.as_str()).unwrap_or_default() {
            "Inhibit" => {}
            // When the screen is locked or dark says when somebody is away. No app is told (D184).
            "CreateMonitor" => {
                self.answer(call, &ENDED)?;
                return Ok(request_of(call).and_then(|path| self.requests.refuse(&path, now)));
            }
            "QueryEndResponse" => return self.answer(call, &()).map(|()| None),
            _ => return self.refuse(call, "org.freedesktop.DBus.Error.UnknownMethod", "No such method").map(|()| None),
        }
        let body = call.body();
        let Ok((path, app, _window, flags, _options)) = body.deserialize::<(ObjectPath<'_>, &str, &str, u32, HashMap<&str, Value<'_>>)>() else {
            return self.refuse(call, "org.freedesktop.DBus.Error.InvalidArgs", "The arguments do not fit").map(|()| None);
        };
        // The app may hear of it, and hears no more than that.
        match self.requests.ask(&path, app, flags, now) {
            Outcome::Held => self.answer(call, &())?,
            Outcome::Over | Outcome::Other => self.refuse(call, "org.freedesktop.DBus.Error.Failed", "Not taken")?,
            Outcome::Refused(reason) => {
                self.log(reason, now);
                self.refuse(call, "org.freedesktop.DBus.Error.Failed", "Not taken")?;
            }
        }
        Ok(connection_of(&path))
    }

    /// The bus tells of the end of each connection that has a request here, or one that was not taken and
    /// is not closed, and of no other's.
    fn follow(&mut self, name: &str) -> zbus::Result<()> {
        match (self.requests.has_open(name), self.followed.get(name).copied()) {
            (None, Some(watch)) => {
                self.followed.remove(name);
                watch.map_or(Ok(()), |watch| self.unwatch(name, watch))
            }
            // (Where the bus did not take a watch, it is asked again for the next request that is held.)
            (Some(_), None) | (Some(true), Some(None)) => {
                self.watches = self.watches.wrapping_add(1);
                self.followed.insert(name.into(), Some(self.watches));
                // In this order: what ends between the two is told of, and what had ended is not there.
                for question in [to_bus("AddMatch", false, &rule(name))?, to_bus("NameHasOwner", false, &name)?] {
                    self.gate.expect(&question, name, self.watches);
                    self.out.push(question);
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn unwatch(&mut self, name: &str, watch: u64) -> zbus::Result<()> {
        self.gate.forget(watch);
        self.out.push(to_bus("RemoveMatch", true, &rule(name))?);
        Ok(())
    }

    fn answer(&mut self, call: &Message, body: &(impl serde::Serialize + DynamicType)) -> zbus::Result<()> {
        self.out.push(Message::method_return(&call.header())?.build(body)?);
        Ok(())
    }

    fn refuse(&mut self, call: &Message, error: &'static str, words: &'static str) -> zbus::Result<()> {
        self.out.push(Message::error(&call.header(), error)?.build(&words)?);
        Ok(())
    }

    /// Why an app was refused, for the journal: each reason once in a while, and no word of the app's.
    fn log(&mut self, reason: &'static str, now: Instant) {
        const ONCE_IN: Duration = Duration::from_secs(60);
        if self.said.get(reason).is_none_or(|said| now.saturating_duration_since(*said) >= ONCE_IN) {
            self.said.insert(reason, now);
            say(format_args!("a request to keep the screen on was not taken: {reason}"));
        }
    }
}

fn rule(name: &str) -> String {
    format!("type='signal',sender='{BUS}',interface='{BUS}',member='NameOwnerChanged',arg0='{name}'")
}

fn to_bus(member: &'static str, is_unanswered: bool, body: &(impl serde::Serialize + DynamicType)) -> zbus::Result<Message> {
    let mut call = Message::method_call("/org/freedesktop/DBus", member)?.destination(BUS)?.interface(BUS)?;
    if is_unanswered {
        call = call.with_flags(Flags::NoReplyExpected)?;
    }
    call.build(body)
}

/// The connection that a request's path names: `:1.42` is `1_42` there. The bus gives no name twice.
/// The rest is the app's own word, and one more of the front end's where it still has that
/// path. None: it is no path of the portal's, or too long a one.
fn connection_of(path: &str) -> Option<String> {
    let (name, word) = path.strip_prefix(REQUESTS).filter(|_| path.len() <= LONGEST)?.split_once('/')?;
    let (first, second) = name.split_once('_')?;
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    (is_number(first) && is_number(second) && !word.is_empty()).then(|| format!(":{first}.{second}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: &str = "org.example.Film";

    fn path(connection: u32, word: &str) -> String {
        format!("{REQUESTS}1_{connection}/{word}")
    }

    #[test]
    fn a_path_names_its_connection() {
        assert_eq!(connection_of(&path(42, "word")).as_deref(), Some(":1.42"));
        assert_eq!(connection_of(&path(42, "word/1234")).as_deref(), Some(":1.42"));
        for other in ["", "/", "/org/freedesktop/portal/desktop/request/", "/org/freedesktop/portal/desktop/request/1_42", "/org/freedesktop/portal/desktop/request/1_42/",
            "/org/freedesktop/portal/desktop/request/142/a", "/org/freedesktop/portal/desktop/request/_42/a",
            "/org/freedesktop/portal/desktop/request/1_4_2/a", "/org/freedesktop/portal/desktop/request/org_example/a", "/org/freedesktop/portal/desktop/session/1_42/a"] {
            assert_eq!(connection_of(other), None, "{other}");
        }
    }

    #[test]
    fn a_new_front_end_comes_with_its_name() {
        let gate = Gate::default();
        for owner in [":1.9", ""] {
            let signal = Message::signal("/org/freedesktop/DBus", BUS, "NameOwnerChanged").and_then(|signal| signal.sender(BUS)).and_then(|signal| signal.build(&(FRONT_END, ":1.3", owner)));
            let event = gate.admit(&signal.expect("a signal"), Some(":1.3"));
            assert!(matches!(&event, Some(Event::FrontEnd(new)) if new == owner), "{event:?}");
        }
    }

    #[test]
    fn only_the_screen_is_held() {
        let (mut requests, now) = (Requests::default(), Instant::now());
        for flags in 0..16 {
            let is_held = requests.ask(&path(flags, "a"), APP, flags, now) == Outcome::Held;
            assert_eq!(is_held, flags >= 8, "{flags}");
        }
    }

    #[test]
    fn there_is_an_end_to_how_many() {
        let (mut requests, now) = (Requests::default(), Instant::now());
        let held = (0..100).filter(|n| requests.ask(&path(1, &format!("a{n}")), APP, IDLE, now) == Outcome::Held).count();
        assert_eq!(held, MAX_REQUESTS_OF_ONE);
        let held = (0..2000).filter(|n| requests.ask(&path(*n, "b"), &format!("a.a{n}"), IDLE, now) == Outcome::Held).count();
        assert_eq!(held, MAX_REQUESTS - MAX_REQUESTS_OF_ONE);
        requests.close(&path(1, "a0"), now);
        assert!(matches!(requests.ask(&path(1, "a1"), APP, IDLE, now), Outcome::Refused(_)), "one path, one request");
        requests.close(&path(1, "a1"), now);
        assert!(!requests.callers[":1.1"].open.contains_key(&path(1, "a1")), "and its end is that one's");
        assert_eq!(requests.ask(&path(1, "a0"), APP, IDLE, now + EARLY), Outcome::Held, "with room again");
    }

    #[test]
    fn a_close_that_came_first_ends_its_request() {
        let (mut requests, now) = (Requests::default(), Instant::now());
        requests.close(&path(1, "a"), now);
        assert_eq!(requests.ask(&path(1, "a"), APP, IDLE, now), Outcome::Over);
        assert_eq!(requests.ask(&path(1, "a"), APP, IDLE, now), Outcome::Held, "once, and for one request");
        requests.close(&path(1, "b"), now);
        assert_eq!(requests.ask(&path(1, "b"), APP, IDLE, now + EARLY), Outcome::Held, "and not for ever");
    }

    #[test]
    fn a_close_of_what_was_not_taken_ends_nothing_else() {
        let (mut requests, now) = (Requests::default(), Instant::now());
        assert_eq!(requests.ask(&path(1, "a"), APP, 4, now), Outcome::Other);
        requests.close(&path(1, "a"), now);
        assert_eq!(requests.ask(&path(1, "a"), APP, IDLE, now), Outcome::Held, "the same path, asked again");
        requests.close(&path(1, "a"), now);
        assert!(requests.callers.is_empty(), "nothing is kept of what has ended");
        requests.refuse(&path(1, "a"), now);
        requests.close(&path(1, "a"), now);
        assert_eq!(requests.ask(&path(1, "a"), APP, IDLE, now), Outcome::Held, "and the same after another portal's");
    }

    #[test]
    fn each_close_that_came_first_ends_one_request() {
        let (mut requests, now) = (Requests::default(), Instant::now());
        for _ in 0..3 {
            requests.close(&path(1, "a"), now);
            assert_eq!(requests.ask(&path(1, "a"), APP, IDLE, now), Outcome::Over, "the next one with that path too");
            assert!(requests.callers.is_empty(), "nothing is still to come of it");
        }
        assert_eq!(requests.ask(&path(1, "a"), APP, IDLE, now), Outcome::Held);
        // The same where the first of the two is not one for the screen, or is another portal's.
        requests.close(&path(1, "b"), now);
        assert_eq!(requests.ask(&path(1, "b"), APP, 4, now), Outcome::Other);
        requests.close(&path(1, "b"), now);
        assert_eq!(requests.ask(&path(1, "b"), APP, IDLE, now), Outcome::Over);
        requests.close(&path(1, "c"), now);
        requests.refuse(&path(1, "c"), now);
        requests.close(&path(1, "c"), now);
        assert_eq!(requests.ask(&path(1, "c"), APP, IDLE, now), Outcome::Over);
        // The end of a request from before this program was started looks like one that came early.
        requests.close(&path(1, "d"), now);
        assert_eq!(requests.ask(&path(1, "d"), APP, IDLE, now), Outcome::Over);
        requests.close(&path(1, "d"), now);
        assert_eq!(requests.ask(&path(1, "d"), APP, IDLE, now + EARLY), Outcome::Held, "it costs no more than that time");
    }

    #[test]
    fn what_was_refused_makes_room_for_an_early_close() {
        let (mut requests, now) = (Requests::default(), Instant::now());
        requests.ask(&path(0, "open"), APP, IDLE, now);
        for n in 0..70 {
            requests.ask(&path(n, "a"), APP, 4, now);
        }
        assert!(requests.callers.len() == MAX_WITH_PAST && !requests.callers.contains_key(":1.69") && requests.made_room.is_none(), "it makes none for its like");
        for n in 100..100 + MAX_WITH_PAST as u32 {
            assert!(!requests.callers[":1.0"].past.is_empty(), "{n}: who has something open is the last to make room");
            requests.close(&path(n, "a"), now);
            let made_room = requests.made_room.take().expect("a connection");
            assert!(made_room == ":1.0" || !requests.callers.contains_key(&made_room), "{made_room}");
        }
        assert!(requests.callers[":1.0"].past.is_empty() && requests.callers[":1.0"].open.len() == 1, "what is open stays");
        requests.close(&path(200, "a"), now);
        assert!(requests.made_room.is_none() && !requests.callers.contains_key(":1.200"), "early ones make none");
        for n in 100..100 + MAX_WITH_PAST as u32 {
            assert_eq!(requests.ask(&path(n, "a"), APP, IDLE, now), Outcome::Over, "{n}");
        }
    }

    #[test]
    fn only_its_own_connection_pushes_a_path_out() {
        let (mut requests, now) = (Requests::default(), Instant::now());
        requests.close(&path(1, "early"), now);
        requests.ask(&path(1, "refused"), APP, 4, now);
        for n in 0..1000 {
            requests.close(&path(2, &format!("a{n}")), now);
            requests.ask(&path(3, &format!("a{n}")), APP, 4, now);
            requests.close(&path(1000 + n, "a"), now);
        }
        assert_eq!([":1.1", ":1.2"].map(|name| requests.callers[name].past.len()), [2, MAX_PAST]);
        assert!(!requests.callers.contains_key(":1.3"), "what was refused made room for what came early");
        assert_eq!(requests.callers.len(), MAX_WITH_PAST);
        requests.close(&path(1, "refused"), now);
        assert_eq!(requests.ask(&path(1, "refused"), APP, IDLE, now), Outcome::Held);
        assert_eq!(requests.ask(&path(1, "early"), APP, IDLE, now), Outcome::Over);
        // One of which nothing is remembered is served as any other, and what waited long enough makes room.
        // (The first has nothing left to remember, and its place goes to the 5000th.)
        requests.close(&path(5000, "a"), now);
        requests.close(&path(5001, "a"), now);
        assert_eq!(requests.ask(&path(5001, "a"), "a.a", IDLE, now), Outcome::Held);
        requests.close(&path(5002, "a"), now + EARLY);
        assert!(requests.callers.contains_key(":1.5002") && requests.callers.len() < 10, "{}", requests.callers.len());
    }

    #[test]
    fn who_has_nothing_open_or_refused_is_not_followed() {
        let (mut requests, now) = (Requests::default(), Instant::now());
        requests.close(&path(1, "a"), now);
        assert_eq!(requests.has_open(":1.1"), None);
        requests.ask(&path(1, "b"), APP, 4, now);
        assert_eq!(requests.has_open(":1.1"), Some(false));
        requests.ask(&path(1, "c"), APP, IDLE, now);
        assert_eq!((requests.has_open(":1.1"), requests.apps().len()), (Some(true), 1));
        requests.give_up(":1.1", now);
        assert_eq!((requests.has_open(":1.1"), requests.apps().len()), (Some(false), 0));
        requests.close(&path(1, "c"), now);
        assert_eq!(requests.ask(&path(1, "c"), APP, IDLE, now), Outcome::Held, "what was given up is closed as what was refused");
        requests.leave(":1.1");
        assert!(requests.callers.is_empty() && requests.has_open(":1.1").is_none());
    }
}
