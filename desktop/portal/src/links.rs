//! `org.freedesktop.impl.portal.AppChooser`, for links alone: a sandboxed app asks the portal's front
//! end to open one. A web link is answered with the person's web browser (README.md, "Web links"), an
//! app's own kind of link, from a browser, with that app (`links/app.rs`, docs/app-links.md).
//!
//! - **Only right after the person's press in that app** (D234, D255): the compositor is asked
//!   (`links/press.rs`). An app that asked without one is not asked about again for a moment.
//! - **The address is not read.** The front end has it and hands it on; nothing here looks at it,
//!   logs it or keeps it.
//! - **Everything else is answered "cancelled"**: files, folders, no press.
//!
//! **The question of an app's own link is not drawn yet**, and nothing keeps a choice: [`Real`] says
//! no to the first, so no such link is opened.
//!
//! The requests are changed by one task, in the order the bus has them. What waits for a disk or the
//! compositor is a task of each request's own.
mod app;
mod installed;
mod press;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use kit_core::apps::{DefaultFrom, Disks, Places, Reason, kinds};
use kit_core::entries::{self, Defaults};
use rouge_bus::send;
use rouge_portal::app::is_app_id;
use tokio::sync::{Semaphore, mpsc, oneshot};
use tokio::task::AbortHandle;
use zbus::message::Type;
use zbus::zvariant::{ObjectPath, Value};
use zbus::{Connection, Message};

use self::app::{Card, Computer, Installed, Kept, NO_PRESS, Question, Reply, Store};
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
/// The same for apps' own links, which may wait for the person: beside the web links', so that they
/// never keep one of those out.
const MAX_OWN_REQUESTS: usize = 4;
/// The most apps the front end may offer, and the longest name of one.
const MAX_CHOICES: usize = 1024;
const MAX_CHOICE: usize = 255;
/// How long finding the browser may take, the wait for its turn included, and before that the
/// compositor's answer. The person's press counts for some seconds, and the browser's window has to come within them.
const BROWSER_WITHIN: Duration = Duration::from_secs(3);
const PRESS_WITHIN: Duration = Duration::from_secs(2);
/// An app that asked without a press is refused at once for this long, with no question to the
/// compositor: a `Close` and a new request cost it nothing otherwise.
const UNPRESSED_FOR: Duration = Duration::from_millis(500);
/// The most apps that are remembered so; the oldest goes first.
const MAX_UNPRESSED: usize = 64;
/// The same trouble is said once in this time.
const SAID_ONCE_IN: Duration = Duration::from_secs(60);

/// The browser and the token for it, or why the link is not opened.
#[derive(Debug)]
pub struct Answer {
    result: Result<(String, String), &'static str>,
    /// What is logged beside it.
    note: Option<&'static str>,
}

/// What this module's task waits for.
#[derive(Debug)]
pub enum Event {
    /// The front end calls.
    Called(Message),
    /// The front end has gone, or another one is there.
    FrontEnd,
    /// The request with this path has its answer.
    Done(String, Answer),
}

/// What decides, where a message is read, whether it comes here: the front end's calls of the chooser,
/// and its `Close` of a request that is open here. It knows the open ones as of the message before.
#[derive(Debug, Clone, Default)]
pub struct Gate(Arc<Mutex<HashSet<String>>>);

impl Gate {
    /// `front_end`: who that is, as of the message before.
    pub fn admit(&self, message: &Message, front_end: Option<&str>) -> Option<Event> {
        let header = message.header();
        // (With no front end there is nobody to answer, also not a message that names no sender.)
        let front_end = front_end?;
        if message.message_type() != Type::MethodCall || header.sender().is_none_or(|sender| sender.as_str() != front_end) {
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

    /// The front end has changed: what was open is none of the next one's. To be called where that
    /// is read, before any message of the new one is.
    pub fn clear(&self) {
        self.lock().clear();
    }

    fn lock(&self) -> MutexGuard<'_, HashSet<String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A request that has no answer yet.
struct Open {
    app: String,
    /// The link is of an app's own kind.
    is_own_kind: bool,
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
    /// The apps whose last question found no press, or was not waited for, and when.
    unpressed: HashMap<String, Instant>,
    disks: Arc<Disks>,
    /// rouge-apps' socket.
    apps: PathBuf,
    /// One look for the browser at a time: its disk may never answer.
    turn: Arc<Semaphore>,
    out: Vec<Message>,
    said: HashMap<&'static str, Instant>,
}

impl Links {
    pub fn new(bus: Connection, gate: Gate, events: mpsc::Receiver<Event>, tell: mpsc::Sender<Event>) -> Self {
        // (With no runtime folder the path leads nowhere, and no app's link is opened.)
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|folder| folder.is_absolute());
        let apps = runtime.map(|folder| folder.join("rouge-apps/apps")).unwrap_or_default();
        Self { bus, gate, events, tell, apps, open: HashMap::new(), unpressed: HashMap::new(), disks: Arc::default(), turn: Arc::new(Semaphore::new(1)), out: Vec::new(), said: HashMap::new() }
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
                Ok(())
            }
            Event::Done(path, answer) => {
                let Some(open) = self.end(&path) else { return Ok(()) };
                if matches!(answer.result, Err(NO_PRESS)) {
                    self.keep_out(&open.app);
                } else {
                    self.unpressed.remove(&open.app);
                }
                if let Some(note) = answer.note {
                    self.log(open.is_own_kind, note);
                }
                match answer.result {
                    Ok((choice, token)) => self.answer(&open.call, DONE, HashMap::from([("choice", Value::from(choice)), ("activation_token", Value::from(token))])),
                    Err(why) => {
                        self.log(open.is_own_kind, why);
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

    /// `app` is refused from now on, for `UNPRESSED_FOR`.
    fn keep_out(&mut self, app: &str) {
        let now = Instant::now();
        self.unpressed.retain(|_, since| now.saturating_duration_since(*since) < UNPRESSED_FOR);
        if self.unpressed.len() >= MAX_UNPRESSED && !self.unpressed.contains_key(app) {
            let oldest = self.unpressed.iter().min_by_key(|(_, since)| **since).map(|(app, _)| app.clone());
            oldest.and_then(|app| self.unpressed.remove(&app));
        }
        self.unpressed.insert(app.to_owned(), now);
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
        let content_type = match options.get("content_type") {
            Some(Value::Str(kind)) => kind.as_str(),
            _ => "",
        };
        let is_web = WEB_LINKS.contains(&content_type);
        let own_kind = app::scheme(content_type).filter(|_| !choices.is_empty());
        let is_own_kind = !is_web;
        let waiting = self.open.values().filter(|open| open.is_own_kind == is_own_kind).count();
        // (The front end gives no id for a program in no sandbox that it cannot name.)
        let is_taken = (is_web || own_kind.is_some())
            && is_app_id(app)
            && choices.len() <= MAX_CHOICES
            && choices.iter().all(|choice| choice.len() <= MAX_CHOICE)
            && !self.open.contains_key(&path)
            && waiting < if is_own_kind { MAX_OWN_REQUESTS } else { MAX_REQUESTS }
            && self.open.values().all(|open| open.app != app)
            && self.unpressed.get(app).is_none_or(|since| since.elapsed() >= UNPRESSED_FOR);
        if !is_taken {
            if !self.open.contains_key(&path) {
                self.gate.lock().remove(&path);
            }
            return self.answer(call, CANCELED, HashMap::new());
        }
        let choices: Vec<String> = choices.into_iter().map(String::from).collect();
        let real = Real { bus: self.bus.clone(), disks: self.disks.clone(), turn: self.turn.clone(), apps: self.apps.clone() };
        let (tell, done, asks) = (self.tell.clone(), path.clone(), app.to_owned());
        let own_kind = own_kind.map(String::from);
        let task = tokio::spawn(async move {
            let answer = match own_kind {
                Some(scheme) => Answer { result: app::open(&real, &real, &real, &asks, &scheme, &choices).await, note: None },
                None => answer(real, asks, choices).await,
            };
            let _ = tell.send(Event::Done(done, answer)).await;
        });
        // Until it is known that the person pressed: a `Close` may come first.
        self.keep_out(app);
        self.open.insert(path, Open { app: app.to_owned(), is_own_kind, call: call.clone(), task: task.abort_handle() });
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
    fn log(&mut self, is_own_kind: bool, why: &'static str) {
        let now = Instant::now();
        if !why.is_empty() && self.said.get(why).is_none_or(|said| now.saturating_duration_since(*said) >= SAID_ONCE_IN) {
            self.said.insert(why, now);
            let what = if is_own_kind { "an app's" } else { "a web" };
            say(format_args!("opening {what} link: {why}"));
        }
    }
}

/// What the program has of the computer, and in the place of the question card and the store.
struct Real {
    bus: Connection,
    disks: Arc<Disks>,
    turn: Arc<Semaphore>,
    apps: PathBuf,
}

impl Real {
    /// `look` at the installed apps and the lists of defaults, on a thread of its own, one at a time.
    async fn look<T: Send + 'static>(&self, look: impl FnOnce(&Places, &Disks) -> T + Send + 'static) -> Option<T> {
        let turn = self.turn.clone().acquire_owned().await.ok()?;
        let disks = self.disks.clone();
        let (found, is_found) = oneshot::channel();
        let thread = std::thread::Builder::new().name("browser".into());
        thread.spawn(move || {
            let _turn = turn;
            let _ = found.send(look(&Places::from_env(), &disks));
        }).ok()?;
        is_found.await.ok()
    }
}

impl Computer for Real {
    async fn press(&self, app: &str) -> Result<Option<String>, ()> {
        press::ask(&self.bus, app).await.map_err(|_| ())
    }

    async fn is_browser(&self, app: &str) -> bool {
        let app = app.to_owned();
        self.look(move |places, disks| is_browser(places, disks, &app)).await.unwrap_or(false)
    }

    async fn links(&self, scheme: &str) -> Option<Vec<Installed>> {
        installed::ask(&self.apps, scheme).await
    }
}

/// Until the desktop draws the question: the answer is no, and nothing says that the screen is unlocked.
impl Card for Real {
    async fn ask(&self, _question: Question) -> Option<Reply> {
        None
    }

    async fn is_unlocked(&self) -> bool {
        false
    }
}

/// Until there is a place that no app can write: nothing is kept.
impl Store for Real {
    async fn kept(&self, _scheme: &str) -> Option<Kept> {
        None
    }

    async fn keep(&self, _scheme: &str, _choice: Kept) {}
}

/// Whether `app` counts as a browser (D473): the one the image's list names for web links, or the one the
/// person chose. That an app declares web links, also alone, is not enough.
fn is_browser(places: &Places, disks: &Disks, app: &str) -> bool {
    let entry = format!("{app}.desktop");
    if Defaults::read(&places.image).for_kind(BROWSER_KIND).first() == Some(&entry) {
        return true;
    }
    let Ok(Some(links)) = kinds::for_kind(BROWSER_KIND, places, disks) else { return false };
    matches!(links.found.default, Ok((id, DefaultFrom::Person)) if id == app)
}

/// The browser and a token for it, or why not. The compositor is asked first, at once: the press
/// that is meant is the last one as the request comes. With no browser nothing opens, so nothing is
/// lost with the press.
async fn answer(real: Real, app: String, choices: Vec<String>) -> Answer {
    let token = match tokio::time::timeout(PRESS_WITHIN, real.press(&app)).await {
        Ok(Ok(Some(token))) => token,
        Ok(Ok(None)) => return Answer { result: Err(NO_PRESS), note: None },
        _ => return Answer { result: Err("the compositor does not say whether the person pressed anything"), note: None },
    };
    let look = real.look(move |places, disks| browser(places, disks, &choices));
    let unread = (Err("the installed apps could not be read"), None);
    let (browser, note) = tokio::time::timeout(BROWSER_WITHIN, look).await.ok().flatten().unwrap_or(unread);
    Answer { result: browser.map(|browser| (browser, token)), note }
}

/// The web browser that opens a link, among the apps that the front end `offered`, or why there is none;
/// and what is logged beside it.
///
/// The default, by the rules of default apps (kit/docs/proposals/default-apps.md): the person's choice,
/// the image's, or the only app that opens links. Where that gives none, or one that is not offered, no
/// one is asked yet (T644): of the offered apps that open `https` links and say they are web browsers,
/// the first by id, so that it is always the same one.
fn browser(places: &Places, disks: &Disks, offered: &[String]) -> (Result<String, &'static str>, Option<&'static str>) {
    let unread = (Err("the installed apps could not be read"), None);
    let Ok(Some(links)) = kinds::for_kind(BROWSER_KIND, places, disks) else { return unread };
    let is_offered = |id: &str| offered.iter().any(|choice| choice == id);
    let note = matches!(links.found.default, Err(Reason::ChoicesUnreadable)).then_some("the person's choices of apps cannot be read");
    if let Ok((id, _)) = &links.found.default
        && is_offered(id)
    {
        return (Ok(id.clone()), note);
    }
    let installed = entries::read_installed(&places.folders, &places.locale);
    let is_browser = |id: &str| installed.iter().any(|entry| entry.id == id && entry.is_web_browser);
    let browsers: Vec<&str> = links.found.apps.iter().map(|app| app.id.as_str()).filter(|id| is_browser(id)).collect();
    let why = if browsers.is_empty() { "there is no web browser" } else { "the front end offers no web browser" };
    (browsers.into_iter().filter(|id| is_offered(id)).min().map(String::from).ok_or(why), note)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit_core::entries::{Folder, Locale, Owner};
    use std::path::PathBuf;

    /// A computer with these apps: each one's id, and whether it says it is a web browser. All open
    /// web links.
    fn computer(name: &str, apps: &[(&str, bool)]) -> (PathBuf, Places) {
        let root = std::env::temp_dir().join(format!("rouge-portal-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let folder = root.join("applications");
        std::fs::create_dir_all(&folder).expect("a folder");
        for (id, is_browser) in apps {
            let categories = if *is_browser { "Categories=Network;WebBrowser;\n" } else { "Categories=Network;\n" };
            let entry = format!("[Desktop Entry]\nType=Application\nName={id}\nExec=/bin/sh %u\nMimeType={BROWSER_KIND};\n{categories}");
            std::fs::write(folder.join(format!("{id}.desktop")), entry).expect("an entry");
        }
        let places = Places {
            folders: vec![Folder { path: folder.clone(), of: Owner::Apps }],
            saved: root.join("mimeapps.list"),
            image: folder.join("mimeapps.list"),
            mime: root.join("mime"),
            text_kinds: root.join("text-kinds.list"),
            own_folders: Vec::new(),
            has_manager: false,
            is_sandboxed: false,
            programs: vec!["/bin".into()],
            locale: Locale::new("C"),
            home: root.clone(),
            env: Vec::new(),
        };
        (root, places)
    }

    fn choose(places: &Places, offered: &[&str]) -> (Result<String, &'static str>, Option<&'static str>) {
        let offered: Vec<String> = offered.iter().map(ToString::to_string).collect();
        browser(places, &Disks::default(), &offered)
    }

    fn the(id: &str) -> (Result<String, &'static str>, Option<&'static str>) {
        (Ok(id.into()), None)
    }

    fn chosen(file: &std::path::Path, id: &str) {
        std::fs::write(file, format!("[Default Applications]\n{BROWSER_KIND}={id}.desktop\n")).expect("a list");
    }

    #[test]
    fn of_two_browsers_with_none_chosen_one_is_taken_all_the_same() {
        let (root, places) = computer("two", &[("b.Second", true), ("a.First", true)]);
        assert_eq!(choose(&places, &["b.Second", "a.First"]), the("a.First"));
        assert_eq!(choose(&places, &["b.Second"]), the("b.Second"), "of those offered");
        assert_eq!(choose(&places, &[]).0, Err("the front end offers no web browser"));
        chosen(&places.image, "b.Second");
        assert_eq!(choose(&places, &["a.First", "b.Second"]), the("b.Second"), "the image's choice");
        chosen(&places.saved, "a.First");
        assert_eq!(choose(&places, &["a.First", "b.Second"]), the("a.First"), "the person's");
        std::fs::remove_dir_all(root).expect("removed");
    }

    #[test]
    fn for_an_apps_own_link_a_browser_is_the_images_or_the_persons_choice() {
        let (root, places) = computer("who", &[("a.Only", true)]);
        let is = |app: &str| is_browser(&places, &Disks::default(), app);
        assert!(!is("a.Only"), "the only app that declares web links");
        std::fs::write(places.folders[0].path.join("b.Second.desktop"), format!("[Desktop Entry]\nType=Application\nName=b\nExec=/bin/sh %u\nMimeType={BROWSER_KIND};\nCategories=WebBrowser;\n")).expect("an entry");
        chosen(&places.image, "a.Only");
        assert!(is("a.Only") && !is("b.Second"), "the image's");
        chosen(&places.saved, "b.Second");
        assert!(is("a.Only") && is("b.Second"), "the system's stays one beside the person's");
        chosen(&places.saved, "org.example.Gone");
        assert!(!is("org.example.Gone") && !is("b.Second"), "a choice of an app that is not there");
        std::fs::remove_file(&places.saved).expect("removed");
        std::fs::create_dir(&places.saved).expect("a list that cannot be read");
        assert!(is("a.Only") && !is("b.Second"), "choices that cannot be read");
        assert!(!is("") && !is("a"), "no app");
        std::fs::remove_dir_all(root).expect("removed");
    }

    #[test]
    fn an_app_that_only_takes_links_is_not_picked_for_a_browser() {
        let (root, places) = computer("claims", &[("a.Claims", false), ("b.Browser", true)]);
        assert_eq!(choose(&places, &["a.Claims", "b.Browser"]), the("b.Browser"));
        assert_eq!(choose(&places, &["a.Claims"]).0, Err("the front end offers no web browser"));
        std::fs::remove_dir_all(root).expect("removed");
        let (root, places) = computer("claims-two", &[("a.Claims", false), ("b.Claims", false)]);
        assert_eq!(choose(&places, &["a.Claims", "b.Claims"]).0, Err("there is no web browser"));
        std::fs::remove_dir_all(root).expect("removed");
    }

    #[test]
    fn a_choice_that_is_gone_or_cannot_be_read_does_not_stop_a_link() {
        let (root, places) = computer("gone", &[("b.Second", true), ("a.First", true)]);
        let offered = ["a.First", "b.Second"];
        chosen(&places.saved, "org.example.Gone");
        assert_eq!(choose(&places, &offered), the("a.First"));
        std::fs::remove_file(&places.saved).expect("removed");
        std::fs::create_dir(&places.image).expect("a list that cannot be read");
        assert_eq!(choose(&places, &offered), the("a.First"));
        std::fs::create_dir(&places.saved).expect("a list that cannot be read");
        assert_eq!(choose(&places, &offered), (Ok("a.First".into()), Some("the person's choices of apps cannot be read")));
        std::fs::remove_dir_all(root).expect("removed");
    }
}
