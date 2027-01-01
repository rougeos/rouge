//! `org.freedesktop.impl.portal.AppChooser`, for links alone: a sandboxed app asks the portal's front
//! end to open one. A web link is answered with the person's web browser (README.md, "Web links"), an
//! app's own kind of link, from a browser, with that app (`links/app.rs`, docs/app-links.md).
//!
//! - **Only right after the person's press in that app** (D234, D255): the compositor is asked
//!   (`links/press.rs`). An app that asked without one is not asked about again for a moment.
//! - **The address is not read**, but for two things: whether its kind is the one that is named
//!   (`is_of_kind`), and of a link to Settings which page it names. The front end has it and hands it on; nothing here logs or keeps it.
//! - **Everything else is answered "cancelled"**: files, folders, no press.
//!
//! **The question of an app's own link** is drawn by the desktop's program, which takes it from a socket
//! of ours (`links/card.rs`); with none there, no such link is opened that was not chosen before.
//!
//! The requests are changed by one task, in the order the bus has them. What waits for a disk or the
//! compositor is a task of each request's own.
mod app;
mod card;
pub mod installed;
pub mod press;
mod requests;
mod store;

use std::collections::HashMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Duration, Instant};

use kit_core::apps::{DefaultFrom, Disks, Places, Reason, is_public_settings_link, kinds};
use kit_core::entries::{self, Defaults};
use rouge_bus::send;
use rouge_portal::app::is_app_id;
use tokio::sync::{Semaphore, mpsc, oneshot};
use zbus::message::Builder;
use zbus::zvariant::{ObjectPath, Value};
use zbus::{Connection, Message};

use self::app::{Computer, Installed, NO_PRESS};
use self::requests::{Asked, Open, Requests, Task};
use crate::dialogs::{REQUEST, entry};
use crate::{PATH, say};

pub use self::card::{Desk, listen_in};
pub use self::requests::Gate;

const CHOOSER: &str = "org.freedesktop.impl.portal.AppChooser";
/// The kinds of the links that are opened, as the front end names them.
const WEB_LINKS: [&str; 2] = ["x-scheme-handler/http", "x-scheme-handler/https"];
/// What the browser is the default for: an app that opens one of the two opens both.
const BROWSER_KIND: &str = "x-scheme-handler/https";

/// The scheme of the links to Settings' pages.
const SETTINGS_KIND: &str = "rouge-settings";

/// The portal's numbers for how a request ended.
const DONE: u32 = 0;
const CANCELED: u32 = 1;
const ENDED: u32 = 2;

/// Open at the same time, in all. An app has one at a time: one press opens one link.
const MAX_REQUESTS: usize = 8;
/// Requests for apps' own links: how many are open as they come, before who asks is known, and how
/// many of those from a browser may go on to an app or the person. Both beside the web links', which
/// these never keep out.
const MAX_OWN_REQUESTS: usize = 32;
const MAX_OWN_PLACES: usize = 4;
/// Looks for the browser at the same time: one whose disk never answers leaves a place for the next.
const MAX_LOOKS: usize = 2;
/// How long finding the browser may take, the wait for its turn included, and before that the
/// compositor's answer. The person's press counts for some seconds, and the browser's window has to come within them.
const BROWSER_WITHIN: Duration = Duration::from_secs(3);
const PRESS_WITHIN: Duration = Duration::from_secs(2);
/// How long the compositor gets to take where a link goes, before it is answered all the same.
const GOES_TO_WITHIN: Duration = Duration::from_secs(1);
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
    /// The front end calls; for `ChooseApplication`, with the request's number.
    Called(Message, Option<Asked>),
    /// The front end has gone, or another one is there.
    FrontEnd,
    /// The request with this path and number has its answer.
    Done(String, u64, Answer),
}

pub struct Links {
    bus: Connection,
    events: mpsc::Receiver<Event>,
    tell: mpsc::Sender<Event>,
    requests: Requests,
    /// The apps whose last question found no press, or was not waited for, and when.
    unpressed: HashMap<String, Instant>,
    disks: Arc<Disks>,
    /// The looks for the browser: `MAX_LOOKS` for web links, and as many of their own for apps' links.
    turn: Arc<Semaphore>,
    own_turn: Arc<Semaphore>,
    /// `MAX_OWN_PLACES`.
    places: Arc<Semaphore>,
    /// rouge-apps' socket.
    apps: PathBuf,
    /// The questions that wait for the person.
    desk: Arc<Desk>,
    answers: store::Answers,
    out: Vec<Message>,
    said: HashMap<&'static str, Instant>,
}

impl Links {
    pub fn new(bus: Connection, gate: Gate, events: mpsc::Receiver<Event>, tell: mpsc::Sender<Event>, desk: Arc<Desk>) -> Self {
        // (With no runtime folder the path leads nowhere, and no app's link is opened.)
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|folder| folder.is_absolute());
        let apps = runtime.map(|folder| folder.join("rouge-apps/apps")).unwrap_or_default();
        let own_turn = Arc::new(Semaphore::new(MAX_LOOKS));
        let places = Arc::new(Semaphore::new(MAX_OWN_PLACES));
        Self { bus, events, tell, apps, desk, answers: store::Answers::default(), own_turn, places, requests: Requests::new(gate), unpressed: HashMap::new(), disks: Arc::default(), turn: Arc::new(Semaphore::new(MAX_LOOKS)), out: Vec::new(), said: HashMap::new() }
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
            Event::Called(call, asked) => {
                let done = self.called(&call, asked.as_ref());
                if let Some(asked) = asked {
                    self.requests.dealt_with(&asked);
                }
                done
            }
            // Nobody waits for the answers any more.
            Event::FrontEnd => {
                self.requests.drain();
                Ok(())
            }
            Event::Done(path, serial, answer) => {
                let Some(open) = self.requests.done(&path, serial) else { return Ok(()) };
                if matches!(answer.result, Err(NO_PRESS)) {
                    self.keep_out(&open.app);
                } else {
                    self.unpressed.remove(&open.app);
                }
                if let Some(note) = answer.note {
                    self.log(open.is_own_kind, note);
                }
                match answer.result {
                    Ok((choice, token)) => self.answer(open.reply, DONE, HashMap::from([("choice", Value::from(choice)), ("activation_token", Value::from(token))])),
                    Err(why) => {
                        self.log(open.is_own_kind, why);
                        self.answer(open.reply, CANCELED, HashMap::new())
                    }
                }
            }
        }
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

    fn called(&mut self, call: &Message, asked: Option<&Asked>) -> zbus::Result<()> {
        let header = call.header();
        let member = header.member().map(|name| name.as_str()).unwrap_or_default();
        if header.interface().is_some_and(|interface| interface.as_str() == REQUEST) {
            // (The gate took it because it was open when it was read; it may have its answer since.)
            if let Some(open) = header.path().and_then(|path| self.requests.close(path.as_str())) {
                self.answer(open.reply, ENDED, HashMap::new())?;
            }
            self.out.push(Message::method_return(&header)?.build(&())?);
            return Ok(());
        }
        if header.path().is_none_or(|path| path != PATH) {
            return self.refuse(call, "org.freedesktop.DBus.Error.UnknownObject", "No such object");
        }
        match member {
            "ChooseApplication" => self.choose(call, asked.map_or(0, |asked| asked.serial)),
            // The answer is given at once, with what was offered then.
            "UpdateChoices" => {
                self.out.push(Message::method_return(&header)?.build(&())?);
                Ok(())
            }
            _ => self.refuse(call, "org.freedesktop.DBus.Error.UnknownMethod", "No such method"),
        }
    }

    fn choose(&mut self, call: &Message, serial: u64) -> zbus::Result<()> {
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
        let is_fitting = matches!(options.get("uri"), Some(Value::Str(link)) if is_of_kind(link, content_type));
        let own_kind = app::scheme(content_type);
        // A link of Settings' from a sandbox leads to a public page, never to an app's own settings: an
        // app asks for its own by a call (`app_settings.rs`), where the system says who it is (D578).
        let is_shut = own_kind == Some(SETTINGS_KIND) && !matches!(options.get("uri"), Some(Value::Str(link)) if is_public_settings_link(link));
        let is_own_kind = !is_web;
        let waiting = self.requests.count(is_own_kind);
        let reply = Message::method_return(&call.header())?;
        // (The front end gives no id for a program in no sandbox that it cannot name.)
        let is_taken = (is_web || own_kind.is_some())
            && is_fitting
            && !is_shut
            && is_app_id(app)
            && !self.requests.contains(&path)
            && waiting < if is_own_kind { MAX_OWN_REQUESTS } else { MAX_REQUESTS }
            && !self.requests.apps().contains(app)
            && self.unpressed.get(app).is_none_or(|since| since.elapsed() >= UNPRESSED_FOR);
        if !is_taken {
            return self.answer(reply, CANCELED, HashMap::new());
        }
        let real = Real { bus: self.bus.clone(), disks: self.disks.clone(), turn: if is_web { self.turn.clone() } else { self.own_turn.clone() }, apps: self.apps.clone() };
        let (bus, turn) = (self.bus.clone(), real.turn.clone());
        let (tell, done, asks) = (self.tell.clone(), path.clone(), app.to_owned());
        let work: Pin<Box<dyn Future<Output = Answer> + Send>> = match own_kind {
            // (An app's own link goes by rouge-apps alone: what the front end offers is not looked at.)
            Some(scheme) => {
                let (scheme, places, desk, answers) = (scheme.to_owned(), self.places.clone(), self.desk.clone(), self.answers.clone());
                Box::pin(async move { Answer { result: app::open(&real, &*desk, &answers, &places, &asks, &scheme).await, note: None } })
            }
            None => Box::pin(answer(real, asks, choices.into_iter().map(String::from).collect())),
        };
        let task = tokio::spawn(async move {
            let answer = work.await;
            if let Ok((choice, token)) = &answer.result {
                brings_forward(&bus, turn, choice, token).await;
            }
            let _ = tell.send(Event::Done(done, serial, answer)).await;
        });
        // Until it is known that the person pressed: a `Close` may come first.
        self.keep_out(app);
        self.requests.insert(path, Open { serial, app: app.to_owned(), is_own_kind, reply, _task: Task(task.abort_handle()) });
        Ok(())
    }

    fn answer(&mut self, reply: Builder<'static>, response: u32, results: HashMap<&str, Value<'_>>) -> zbus::Result<()> {
        self.out.push(reply.build(&(response, results))?);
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

/// Before the answer, so before the app is started: the compositor is told which app the link goes to
/// (`press::goes_to`). `name` is that of the app's entry, without `.desktop`. Only of a Flatpak's: the
/// compositor knows no other by name, and another shows the token itself. A compositor that does not
/// take it, or an entry that is not read in time, changes nothing else.
async fn brings_forward(bus: &Connection, turn: Arc<Semaphore>, name: &str, token: &str) {
    if token.is_empty() {
        return;
    }
    let name = name.to_owned();
    let Some(until) = Instant::now().checked_add(GOES_TO_WITHIN) else { return };
    let _ = tokio::time::timeout(GOES_TO_WITHIN, async {
        match on_a_thread(turn, move || entry::app_of(&name, until)).await.flatten() {
            Some(app) => press::goes_to(bus, token, &app).await,
            None => Ok(()),
        }
    })
    .await;
}

/// Whether the link is of the kind that `content_type` names: what stands before its first colon,
/// without regard to capitals. The one look at a link: nothing of it leaves this.
fn is_of_kind(link: &str, content_type: &str) -> bool {
    let kind = content_type.strip_prefix("x-scheme-handler/");
    kind.zip(link.split_once(':')).is_some_and(|(kind, (scheme, _))| !scheme.is_empty() && scheme.eq_ignore_ascii_case(kind))
}

/// What the program has of the computer.
struct Real {
    bus: Connection,
    disks: Arc<Disks>,
    turn: Arc<Semaphore>,
    apps: PathBuf,
}

impl Computer for Real {
    async fn press(&self, app: &str) -> Result<Option<String>, ()> {
        press::ask(&self.bus, app).await.map_err(|_| ())
    }

    async fn is_browser(&self, app: &str) -> bool {
        let disks = self.disks.clone();
        let look = on_a_thread(self.turn.clone(), move || {
            let places = Places::from_env();
            (persons_browser(&places, &disks), images_browser(&places))
        });
        let Some((persons, images)) = look.await else { return false };
        counts_as_browser(app, persons.as_deref(), images.as_deref(), &self.apps).await
    }

    async fn links(&self, scheme: &str) -> Option<Vec<Installed>> {
        installed::links(&self.apps, scheme).await
    }
}

/// The browser the person chose for web links. **The one place that reads that choice**, so that it can
/// later come from somewhere else.
fn persons_browser(places: &Places, disks: &Disks) -> Option<String> {
    let links = kinds::for_kind(BROWSER_KIND, places, disks).ok()??;
    links.found.default.ok().and_then(|(id, from)| (from == DefaultFrom::Person).then_some(id))
}

/// The browser that the image's list of default apps names.
fn images_browser(places: &Places) -> Option<String> {
    let defaults = Defaults::read(&places.image);
    defaults.for_kind(BROWSER_KIND).first().and_then(|entry| entry.strip_suffix(".desktop")).map(str::to_string)
}

/// Whether `app` counts as a browser (D473): the person's choice, or the one that comes with the system,
/// which is so only while the copy that runs is the system's. That an app declares web links is not
/// enough.
async fn counts_as_browser(app: &str, persons: Option<&str>, images: Option<&str>, apps: &Path) -> bool {
    persons == Some(app) || (images == Some(app) && installed::is_of_image(apps, app).await)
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
    let disks = real.disks.clone();
    let look = on_a_thread(real.turn.clone(), move || browser(&Places::from_env(), &disks, &choices));
    let unread = (Err("the installed apps could not be read"), None);
    let (browser, note) = tokio::time::timeout(BROWSER_WITHIN, look).await.ok().flatten().unwrap_or(unread);
    Answer { result: browser.map(|browser| (browser, token)), note }
}

/// `look` on a thread of its own, which keeps its place of `turn` until it ends, waited for or not.
async fn on_a_thread<T: Send + 'static>(turn: Arc<Semaphore>, look: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let turn = turn.acquire_owned().await.ok()?;
    let (found, is_found) = oneshot::channel();
    let thread = std::thread::Builder::new().name("browser".into());
    thread.spawn(move || {
        let _turn = turn;
        let _ = found.send(look());
    }).ok()?;
    is_found.await.ok()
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

    /// A stand-in for rouge-apps that answers one `List` with these apps: id and place.
    async fn apps_service(socket: &Path, apps: &[(&str, &str)]) {
        let _ = std::fs::remove_file(socket);
        let listener = tokio::net::UnixListener::bind(socket).expect("a socket");
        let apps: Vec<String> = apps.iter().map(|(id, place)| format!(r#"{{"id":"{id}","place":"{place}"}}"#)).collect();
        let answer = format!(r#"{{"parameters":{{"apps":[{}]}}}}"#, apps.join(","));
        tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("a caller");
            let _ = rouge_portal::wire::read(&stream, 4096).await.expect("a call");
            rouge_portal::wire::write(&stream, answer.as_bytes()).await.expect("written");
        });
    }

    #[test]
    fn for_an_apps_own_link_a_browser_is_the_systems_own_copy_or_the_persons_choice() {
        let (root, places) = computer("who", &[("a.Only", true)]);
        let persons = |places: &Places| persons_browser(places, &Disks::default());
        assert_eq!((persons(&places), images_browser(&places)), (None, None), "the only app that declares web links");
        // With no browser of the system's and none chosen, nobody counts.
        let none = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime");
        assert!(!none.block_on(counts_as_browser("a.Only", None, None, &root.join("no.socket"))));
        std::fs::write(places.folders[0].path.join("b.Second.desktop"), format!("[Desktop Entry]\nType=Application\nName=b\nExec=/bin/sh %u\nMimeType={BROWSER_KIND};\nCategories=WebBrowser;\n")).expect("an entry");
        chosen(&places.image, "a.Only");
        assert_eq!((persons(&places), images_browser(&places).as_deref()), (None, Some("a.Only")), "the image's is no choice of the person's");
        chosen(&places.saved, "b.Second");
        assert_eq!((persons(&places).as_deref(), images_browser(&places).as_deref()), (Some("b.Second"), Some("a.Only")));
        chosen(&places.saved, "org.example.Gone");
        assert_eq!(persons(&places), None, "a choice of an app that is not there");
        std::fs::remove_file(&places.saved).expect("removed");
        std::fs::create_dir(&places.saved).expect("a list that cannot be read");
        assert_eq!(persons(&places), None, "choices that cannot be read");

        let socket = root.join("apps.socket");
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime");
        runtime.block_on(async {
            let counts = async |persons: Option<&str>, images: Option<&str>| counts_as_browser("a.Only", persons, images, &socket).await;
            assert!(counts(Some("a.Only"), None).await);
            assert!(!counts(Some("b.Second"), None).await, "another's choice");
            assert!(!counts(None, Some("a.Only")).await, "rouge-apps does not answer");
            apps_service(&socket, &[("a.Only", "image")]).await;
            assert!(counts(None, Some("a.Only")).await, "the system's copy");
            apps_service(&socket, &[("a.Only", "account")]).await;
            assert!(!counts(None, Some("a.Only")).await, "a copy of the person's under its id");
            apps_service(&socket, &[("b.Second", "image")]).await;
            assert!(!counts(None, Some("a.Only")).await, "not installed");
        });
        std::fs::remove_dir_all(root).expect("removed");
    }

    #[test]
    fn a_links_kind_is_the_one_named() {
        for (link, kind) in [("https://example.org", "https"), ("HTTPS://example.org", "https"), ("Example:x", "example"), ("example:", "example"), ("org.example+a:b:c", "org.example+a")] {
            assert!(is_of_kind(link, &format!("x-scheme-handler/{kind}")), "{link} {kind}");
        }
        for (link, kind) in [("http://example.org", "https"), ("https://example.org", "http"), ("examples:x", "example"), ("example", "example"), ("", "example"), (":x", ""), (" example:x", "example"), ("other:example:x", "example")] {
            assert!(!is_of_kind(link, &format!("x-scheme-handler/{kind}")), "{link} {kind}");
        }
        assert!(!is_of_kind("example:x", "example") && !is_of_kind("text:x", "text/html"));
    }

    #[test]
    fn a_look_that_does_not_end_leaves_room_for_the_next() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().expect("a runtime");
        runtime.block_on(async {
            let turn = Arc::new(Semaphore::new(MAX_LOOKS));
            let (end, ends) = std::sync::mpsc::channel::<()>();
            let within = Duration::from_millis(500);
            let stuck = tokio::time::timeout(within, on_a_thread(turn.clone(), move || ends.recv().is_ok())).await;
            assert!(stuck.is_err());
            assert_eq!(tokio::time::timeout(within, on_a_thread(turn.clone(), || 1)).await, Ok(Some(1)));
            drop(end);
        });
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
