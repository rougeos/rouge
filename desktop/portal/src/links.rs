//! `org.freedesktop.impl.portal.AppChooser`, for web links alone: a sandboxed app asks the portal's
//! front end to open a link, and this answers with the person's web browser (README.md, "Web links").
//!
//! - **Only right after the person's press in that app** (D234, D255): the compositor is asked
//!   (`links/press.rs`). There is no window of ours and no question to anyone.
//! - **The address is not read.** The front end has it and hands it to the browser; nothing here
//!   looks at it, logs it or keeps it.
//! - **Everything else is answered "cancelled"**: files, folders, other schemes, no press.
//!
//! The requests are changed by one task, in the order the bus has them. What waits for a disk or the
//! compositor is a task of each request's own.
mod press;

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use kit_core::apps::{Disks, Places, kinds};
use rouge_portal::app::is_app_id;
use rouge_portal::bus::send;
use tokio::sync::{Semaphore, mpsc, oneshot};
use tokio::task::AbortHandle;
use zbus::message::Type;
use zbus::zvariant::{ObjectPath, Value};
use zbus::{Connection, Message};

use crate::dialogs::REQUEST;
use crate::{PATH, say};

const CHOOSER: &str = "org.freedesktop.impl.portal.AppChooser";
/// The kinds of the links that are opened, as the front end names them.
const WEB_LINKS: [&str; 2] = ["x-scheme-handler/http", "x-scheme-handler/https"];
/// What the browser is the default for: an app that opens one of the two opens both.
const BROWSER_KIND: &str = "x-scheme-handler/https";

/// The portal's numbers for how a request ended.
const DONE: u32 = 0;
const CANCELED: u32 = 1;
const ENDED: u32 = 2;

/// Open at the same time, in all. An app has one at a time: one press opens one link.
const MAX_REQUESTS: usize = 8;
/// The most apps the front end may offer, and the longest name of one.
const MAX_CHOICES: usize = 1024;
const MAX_CHOICE: usize = 255;
/// How long finding the browser may take, the wait for its turn included, and then the compositor's
/// answer. The person's press counts for some seconds, and the browser's window has to come within them.
const BROWSER_WITHIN: Duration = Duration::from_secs(3);
const PRESS_WITHIN: Duration = Duration::from_secs(2);
/// The same trouble is said once in this time.
const SAID_ONCE_IN: Duration = Duration::from_secs(60);

/// What this module's task waits for.
#[derive(Debug)]
pub enum Event {
    /// The front end calls.
    Called(Message),
    /// The front end has gone, or another one is there.
    FrontEnd,
    /// The request with this path has its answer: the browser and the token for it.
    Done(String, Result<(String, String), &'static str>),
}

/// What decides, where a message is read, whether it comes here: the front end's calls of the chooser,
/// and its `Close` of a request that is open here. It knows the open ones as of the message before.
#[derive(Debug, Clone, Default)]
pub struct Gate(Arc<Mutex<HashSet<String>>>);

impl Gate {
    /// `front_end`: who that is, as of the message before.
    pub fn admit(&self, message: &Message, front_end: Option<&str>) -> Option<Event> {
        let header = message.header();
        if message.message_type() != Type::MethodCall || header.sender().map(|sender| sender.as_str()) != front_end {
            return None;
        }
        let interface = header.interface()?.as_str();
        let path = header.path()?.as_str();
        match interface {
            CHOOSER => {
                if header.member()? == "ChooseApplication" && let Ok(handle) = message.body().deserialize_unchecked::<ObjectPath<'_>>() {
                    self.lock().insert(handle.to_string());
                }
                Some(Event::Called(message.clone()))
            }
            REQUEST if header.member()? == "Close" && self.lock().contains(path) => Some(Event::Called(message.clone())),
            _ => None,
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashSet<String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A request that has no answer yet.
struct Open {
    app: String,
    /// The call that is still to be answered.
    call: Message,
    task: AbortHandle,
}

pub struct Links {
    bus: Connection,
    gate: Gate,
    events: mpsc::Receiver<Event>,
    tell: mpsc::Sender<Event>,
    /// By the request's path.
    open: HashMap<String, Open>,
    disks: Arc<Disks>,
    /// One look for the browser at a time: its disk may never answer.
    turn: Arc<Semaphore>,
    out: Vec<Message>,
    said: HashMap<&'static str, Instant>,
}

impl Links {
    pub fn new(bus: Connection, gate: Gate, events: mpsc::Receiver<Event>, tell: mpsc::Sender<Event>) -> Self {
        Self { bus, gate, events, tell, open: HashMap::new(), disks: Arc::default(), turn: Arc::new(Semaphore::new(1)), out: Vec::new(), said: HashMap::new() }
    }

    /// Returns only when it cannot go on, and says why.
    pub async fn run(mut self) -> String {
        loop {
            let Some(event) = self.events.recv().await else { return "nothing more is heard of the bus".into() };
            let done = self.take(event);
            let failed = match done {
                Ok(()) => send(&self.bus, &mut self.out).await.err().map(|error| error.to_string()),
                Err(error) => Some(error.to_string()),
            };
            if let Some(error) = failed {
                return format!("the opening of web links ended: {error}");
            }
        }
    }

    fn take(&mut self, event: Event) -> zbus::Result<()> {
        match event {
            Event::Called(call) => self.called(&call),
            // Nobody waits for the answers any more.
            Event::FrontEnd => {
                self.open.drain().for_each(|(_, open)| open.task.abort());
                self.gate.lock().clear();
                Ok(())
            }
            Event::Done(path, answer) => {
                let Some(open) = self.end(&path) else { return Ok(()) };
                match answer {
                    Ok((choice, token)) => self.answer(&open.call, DONE, HashMap::from([("choice", Value::from(choice)), ("activation_token", Value::from(token))])),
                    Err(why) => {
                        self.log(why);
                        self.answer(&open.call, CANCELED, HashMap::new())
                    }
                }
            }
        }
    }

    fn end(&mut self, path: &str) -> Option<Open> {
        let open = self.open.remove(path)?;
        self.gate.lock().remove(path);
        Some(open)
    }

    fn called(&mut self, call: &Message) -> zbus::Result<()> {
        let header = call.header();
        let member = header.member().map(|name| name.as_str()).unwrap_or_default();
        if header.interface().is_some_and(|interface| interface.as_str() == REQUEST) {
            // (The gate took it because it was open when it was read; it may have its answer since.)
            if let Some(open) = header.path().and_then(|path| self.end(path.as_str())) {
                open.task.abort();
                self.answer(&open.call, ENDED, HashMap::new())?;
            }
            self.out.push(Message::method_return(&header)?.build(&())?);
            return Ok(());
        }
        if header.path().is_none_or(|path| path != PATH) {
            return self.refuse(call, "org.freedesktop.DBus.Error.UnknownObject", "No such object");
        }
        match member {
            "ChooseApplication" => self.choose(call),
            // The answer is given at once, with what was offered then.
            "UpdateChoices" => {
                self.out.push(Message::method_return(&header)?.build(&())?);
                Ok(())
            }
            _ => self.refuse(call, "org.freedesktop.DBus.Error.UnknownMethod", "No such method"),
        }
    }

    fn choose(&mut self, call: &Message) -> zbus::Result<()> {
        let body = call.body();
        let Ok((handle, app, _window, choices, options)) = body.deserialize::<(ObjectPath<'_>, &str, &str, Vec<&str>, HashMap<&str, Value<'_>>)>() else {
            return self.refuse(call, "org.freedesktop.DBus.Error.InvalidArgs", "The arguments do not fit");
        };
        let path = handle.to_string();
        let is_web = matches!(options.get("content_type"), Some(Value::Str(kind)) if WEB_LINKS.contains(&kind.as_str()));
        // (The front end gives no id for a program in no sandbox that it cannot name.)
        let is_taken = is_web
            && is_app_id(app)
            && choices.len() <= MAX_CHOICES
            && choices.iter().all(|choice| choice.len() <= MAX_CHOICE)
            && !self.open.contains_key(&path)
            && self.open.len() < MAX_REQUESTS
            && self.open.values().all(|open| open.app != app);
        if !is_taken {
            if !self.open.contains_key(&path) {
                self.gate.lock().remove(&path);
            }
            return self.answer(call, CANCELED, HashMap::new());
        }
        let choices = choices.into_iter().map(String::from).collect();
        let work = answer(self.bus.clone(), app.to_owned(), choices, self.disks.clone(), self.turn.clone());
        let (tell, done) = (self.tell.clone(), path.clone());
        let task = tokio::spawn(async move {
            let _ = tell.send(Event::Done(done, work.await)).await;
        });
        self.open.insert(path, Open { app: app.to_owned(), call: call.clone(), task: task.abort_handle() });
        Ok(())
    }

    fn answer(&mut self, call: &Message, response: u32, results: HashMap<&str, Value<'_>>) -> zbus::Result<()> {
        self.out.push(Message::method_return(&call.header())?.build(&(response, results))?);
        Ok(())
    }

    fn refuse(&mut self, call: &Message, error: &'static str, words: &'static str) -> zbus::Result<()> {
        self.out.push(Message::error(&call.header(), error)?.build(&words)?);
        Ok(())
    }

    /// Why a link was not opened, for the journal: each reason once in a while, and no word of the app's.
    fn log(&mut self, why: &'static str) {
        let now = Instant::now();
        if !why.is_empty() && self.said.get(why).is_none_or(|said| now.saturating_duration_since(*said) >= SAID_ONCE_IN) {
            self.said.insert(why, now);
            say(format_args!("a web link was not opened: {why}"));
        }
    }
}

/// The browser and a token for it, or why not; the reason is empty where there is nothing to say (no
/// press). The browser is looked for first, so that a press is spent only on a link that can be opened.
async fn answer(bus: Connection, app: String, choices: Vec<String>, disks: Arc<Disks>, turn: Arc<Semaphore>) -> Result<(String, String), &'static str> {
    let look = async {
        let turn = turn.acquire_owned().await.ok()?;
        let (found, is_found) = oneshot::channel();
        let thread = std::thread::Builder::new().name("browser".into());
        thread.spawn(move || {
            let _turn = turn;
            let _ = found.send(default_browser(&disks));
        }).ok()?;
        is_found.await.ok()?
    };
    let browser = tokio::time::timeout(BROWSER_WITHIN, look).await.ok().flatten();
    let browser = browser.filter(|browser| choices.contains(browser)).ok_or("there is no web browser")?;
    match tokio::time::timeout(PRESS_WITHIN, press::ask(&bus, &app)).await {
        Ok(Ok(Some(token))) => Ok((browser, token)),
        Ok(Ok(None)) => Err(""),
        _ => Err("the compositor does not say whether the person pressed anything"),
    }
}

/// The person's web browser, by the rules of default apps (kit/docs/proposals/default-apps.md): the
/// one they chose, the image's, or the only one there is. None: there is none, or they have to choose.
fn default_browser(disks: &Disks) -> Option<String> {
    let found = kinds::for_kind(BROWSER_KIND, &Places::from_env(), disks).ok()??;
    found.found.default.ok().map(|(id, _)| id)
}
