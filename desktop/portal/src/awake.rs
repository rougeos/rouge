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
//! - **Everything is in one place**, changed by one task, in the order the bus has it.
mod compositor;

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::{mpsc, watch};
use zbus::message::{Flags, Type};
use zbus::zvariant::{DynamicType, ObjectPath, Value};
use zbus::{Connection, Message};

use crate::bus::{BUS, is_from_bus, send};
use crate::dialogs::{FRONT_END, REQUEST};
use crate::{PATH, say};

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
/// The longest path, and the longest id of an app.
const LONGEST: usize = 255;
/// The front end may send a `Close` before the request it ends. So long is it remembered, and so many
/// of them. As many refused requests are remembered, whose `Close` is not one of these.
const EARLY: Duration = Duration::from_secs(5);
const MAX_EARLY: usize = 64;

/// What the task waits for.
#[derive(Debug)]
pub enum Event {
    /// The front end calls.
    Called(Message),
    /// The front end ends the request of this path, which may be another portal's.
    Closed(String),
    /// Another front end has the name, or none.
    FrontEnd,
    /// This connection to the bus has ended, or cannot be followed.
    Gone(String),
}

/// What decides, where a message is read, whether it comes to the task: only what the front end asks,
/// and what the bus says of the connections that are followed.
#[derive(Debug, Clone, Default)]
pub struct Gate(Arc<Mutex<HashMap<u32, String>>>);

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
                    REQUEST if header.member()? == "Close" => Some(Event::Closed(header.path()?.to_string())),
                    _ => None,
                }
            }
            Type::Signal if is_from_bus(message) && header.member()? == "NameOwnerChanged" => {
                let body = message.body();
                let (name, ..) = body.deserialize::<(&str, &str, &str)>().ok()?;
                match name {
                    FRONT_END => Some(Event::FrontEnd),
                    // Whatever comes of it: who has a connection's name after a change is not who asked.
                    _ => name.starts_with(':').then(|| Event::Gone(name.into())),
                }
            }
            Type::MethodReturn | Type::Error if is_from_bus(message) => {
                let name = self.lock().remove(&header.reply_serial()?.get())?;
                // `AddMatch` is answered with nothing, and `NameHasOwner` with whether it is there.
                let is_there = message.message_type() == Type::MethodReturn && message.body().deserialize::<bool>().unwrap_or(true);
                (!is_there).then_some(Event::Gone(name))
            }
            _ => None,
        }
    }

    /// Said before the bus is asked about this connection.
    fn expect(&self, question: &Message, name: &str) {
        self.lock().insert(question.primary_header().serial_num().get(), name.into());
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u32, String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

struct Request {
    app: String,
    /// The app's connection to the bus.
    connection: String,
}

/// All that is held.
#[derive(Default)]
struct Requests {
    /// By its path.
    open: HashMap<String, Request>,
    /// Paths that were closed before they were asked for, the oldest first.
    early: VecDeque<(String, Instant)>,
    /// Paths of what was refused and not closed, the oldest first.
    refused: VecDeque<String>,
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
        self.forget(now);
        self.refused.retain(|refused| refused != path);
        let is_closed = self.early.iter().position(|(early, _)| early == path).and_then(|place| self.early.remove(place)).is_some();
        let outcome = self.judge(path, app, flags, is_closed);
        if matches!(outcome, Outcome::Other | Outcome::Refused(_)) && !is_closed && path.len() <= LONGEST {
            if self.refused.len() >= MAX_EARLY {
                self.refused.pop_front();
            }
            self.refused.push_back(path.into());
        }
        outcome
    }

    fn judge(&mut self, path: &str, app: &str, flags: u32, is_closed: bool) -> Outcome {
        if flags & IDLE == 0 {
            return Outcome::Other;
        }
        let Some(connection) = connection_of(path).filter(|_| path.len() <= LONGEST) else { return Outcome::Refused("the request's path is not the portal's") };
        if !is_app_id(app) {
            return Outcome::Refused("the person could not be told which app asks");
        }
        if is_closed {
            return Outcome::Over;
        }
        // The front end sees to it that a path stands for one request, and nothing here rests on that.
        let is_known = self.open.contains_key(path);
        let of_one = self.open.values().filter(|request| request.app == app).count();
        if is_known || of_one >= MAX_REQUESTS_OF_ONE || self.open.len() >= MAX_REQUESTS {
            return Outcome::Refused("too many requests at the same time");
        }
        self.open.insert(path.into(), Request { app: app.into(), connection });
        Outcome::Held
    }

    fn close(&mut self, path: &str, now: Instant) {
        self.forget(now);
        if self.open.remove(path).is_some() || path.len() > LONGEST {
            return;
        }
        if let Some(place) = self.refused.iter().position(|refused| refused == path) {
            self.refused.remove(place);
            return;
        }
        if self.early.len() >= MAX_EARLY {
            self.early.pop_front();
        }
        self.early.push_back((path.into(), now));
    }

    fn forget(&mut self, now: Instant) {
        self.early.retain(|(_, closed)| now.saturating_duration_since(*closed) < EARLY);
    }

    fn connections(&self) -> HashSet<String> {
        self.open.values().map(|request| request.connection.clone()).collect()
    }

    fn apps(&self) -> BTreeSet<String> {
        self.open.values().map(|request| request.app.clone()).collect()
    }
}

pub struct Awake {
    bus: Connection,
    events: mpsc::Receiver<Event>,
    gate: Gate,
    requests: Requests,
    /// The connections whose end the bus tells of.
    followed: HashSet<String>,
    out: Vec<Message>,
    apps: watch::Sender<BTreeSet<String>>,
    said: HashMap<&'static str, Instant>,
}

impl Awake {
    /// With what keeps the compositor told, a task of its own.
    pub fn new(bus: Connection, gate: Gate, events: mpsc::Receiver<Event>) -> Self {
        let (apps, wanted) = watch::channel(BTreeSet::new());
        tokio::spawn(compositor::tell(bus.clone(), wanted));
        Self { bus, events, gate, requests: Requests::default(), followed: HashSet::new(), out: Vec::new(), apps, said: HashMap::new() }
    }

    /// Returns only when it cannot go on, and says why.
    pub async fn run(mut self) -> String {
        loop {
            let Some(event) = self.events.recv().await else { return "nothing more is heard of the bus".into() };
            let done = match self.take(event, Instant::now()) {
                Ok(()) => send(&self.bus, &mut self.out).await,
                Err(error) => Err(error.into()),
            };
            if let Err(error) = done {
                return format!("the requests to keep the screen on ended: {error}");
            }
        }
    }

    fn take(&mut self, event: Event, now: Instant) -> zbus::Result<()> {
        match event {
            Event::Called(call) => self.called(&call, now)?,
            Event::Closed(path) => self.requests.close(&path, now),
            // Nobody could close them any more.
            Event::FrontEnd => self.requests = Requests::default(),
            Event::Gone(name) => self.requests.open.retain(|_, request| request.connection != name),
        }
        self.follow()?;
        let apps = self.requests.apps();
        self.apps.send_if_modified(|last| {
            let is_new = *last != apps;
            *last = apps;
            is_new
        });
        Ok(())
    }

    fn called(&mut self, call: &Message, now: Instant) -> zbus::Result<()> {
        let header = call.header();
        if header.path().is_none_or(|path| path != PATH) {
            return self.refuse(call, "org.freedesktop.DBus.Error.UnknownObject", "No such object");
        }
        match header.member().map(|name| name.as_str()).unwrap_or_default() {
            "Inhibit" => {}
            // When the screen is locked or dark says when somebody is away. No app is told (D184).
            "CreateMonitor" => return self.answer(call, &ENDED),
            "QueryEndResponse" => return self.answer(call, &()),
            _ => return self.refuse(call, "org.freedesktop.DBus.Error.UnknownMethod", "No such method"),
        }
        let body = call.body();
        let Ok((path, app, _window, flags, _options)) = body.deserialize::<(ObjectPath<'_>, &str, &str, u32, HashMap<&str, Value<'_>>)>() else {
            return self.refuse(call, "org.freedesktop.DBus.Error.InvalidArgs", "The arguments do not fit");
        };
        match self.requests.ask(&path, app, flags, now) {
            Outcome::Held | Outcome::Over => self.answer(call, &()),
            // The app may hear of it, and hears no more than that.
            Outcome::Other => self.refuse(call, "org.freedesktop.DBus.Error.Failed", "Not taken"),
            Outcome::Refused(reason) => {
                self.log(reason, now);
                self.refuse(call, "org.freedesktop.DBus.Error.Failed", "Not taken")
            }
        }
    }

    /// The bus tells of the end of each connection that has a request, and of no other's.
    fn follow(&mut self) -> zbus::Result<()> {
        let wanted = self.requests.connections();
        for name in self.followed.difference(&wanted) {
            self.out.push(to_bus("RemoveMatch", true, &rule(name))?);
        }
        for name in wanted.difference(&self.followed) {
            // In this order: what ends between the two is told of, and what had ended is not there.
            for question in [to_bus("AddMatch", false, &rule(name))?, to_bus("NameHasOwner", false, name)?] {
                self.gate.expect(&question, name);
                self.out.push(question);
            }
        }
        self.followed = wanted;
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
/// path.
fn connection_of(path: &str) -> Option<String> {
    let (name, word) = path.strip_prefix(REQUESTS)?.split_once('/')?;
    let (first, second) = name.split_once('_')?;
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    (is_number(first) && is_number(second) && !word.is_empty()).then(|| format!(":{first}.{second}"))
}

/// An app's id, as the compositor takes it: elements of letters, digits, `_` and `-`, two at the
/// least, with a dot between them.
fn is_app_id(id: &str) -> bool {
    let is_element = |element: &str| !element.is_empty() && element.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-');
    id.len() <= LONGEST && id.contains('.') && id.split('.').all(is_element)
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
    fn an_app_is_named_as_the_compositor_takes_it() {
        for id in [APP, "a.b", "org.example.An-App_2"] {
            assert!(is_app_id(id), "{id}");
        }
        for id in ["", "Film", ".", "a.", ".a", "a..b", "a.b/c", "a.b c", "a.b\n", "a.é", &format!("a.{}", "b".repeat(254))] {
            assert!(!is_app_id(id), "{id}");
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
        for n in 0..1000 {
            requests.close(&path(n, "c"), now);
        }
        assert_eq!(requests.early.len(), MAX_EARLY);
    }

    #[test]
    fn a_close_of_what_was_refused_ends_nothing_else() {
        let (mut requests, now) = (Requests::default(), Instant::now());
        assert_eq!(requests.ask(&path(1, "a"), APP, 4, now), Outcome::Other);
        requests.close(&path(1, "a"), now);
        assert_eq!(requests.ask(&path(1, "a"), APP, IDLE, now), Outcome::Held, "the same path, asked again");
        assert_eq!(requests.ask(&path(1, "a"), APP, 4, now), Outcome::Other);
        requests.close(&path(1, "a"), now);
        assert!(requests.open.is_empty(), "what is open is closed first");
        for n in 0..1000 {
            requests.ask(&path(n, "b"), APP, 4, now);
        }
        assert_eq!(requests.refused.len(), MAX_EARLY);
    }
}
