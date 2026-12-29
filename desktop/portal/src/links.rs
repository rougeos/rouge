//! `org.freedesktop.impl.portal.AppChooser`, for web links alone: a sandboxed app asks the portal's
//! front end to open a link, and this answers with the person's web browser (README.md, "Web links").
//!
//! - **Only right after the person's press in that app** (D234, D255): the compositor is asked
//!   (`links/press.rs`). There is no window of ours and no question to anyone.
//!   An app that asked without one is not asked about again for a moment.
//! - **The address is not read.** The front end has it and hands it to the browser; nothing here
//!   looks at it, logs it or keeps it.
//! - **Everything else is answered "cancelled"**: files, folders, other schemes, no press.
//!
//! The requests are changed by one task, in the order the bus has them. What waits for a disk or the
//! compositor is a task of each request's own.
mod press;
mod requests;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use kit_core::apps::{Disks, Places, Reason, kinds};
use kit_core::entries;
use rouge_bus::send;
use rouge_portal::app::is_app_id;
use tokio::sync::{Semaphore, mpsc, oneshot};
use zbus::zvariant::{ObjectPath, Value};
use zbus::{Connection, Message};

use self::requests::{Asked, Open, Requests, Task};
use crate::dialogs::REQUEST;
use crate::{PATH, say};

pub use self::requests::Gate;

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
/// Looks for the browser at the same time: one whose disk never answers leaves a place for the next.
const MAX_LOOKS: usize = 2;
/// How long finding the browser may take, the wait for its turn included, and before that the
/// compositor's answer. The person's press counts for some seconds, and the browser's window has to come within them.
const BROWSER_WITHIN: Duration = Duration::from_secs(3);
const PRESS_WITHIN: Duration = Duration::from_secs(2);
/// An app that asked without a press is refused at once for this long, with no question to the
/// compositor: a `Close` and a new request cost it nothing otherwise.
const UNPRESSED_FOR: Duration = Duration::from_millis(500);
/// The most apps that are remembered so; the oldest goes first.
const MAX_UNPRESSED: usize = 64;
/// The reason of an answer where the person pressed nothing: there is nothing to say of it.
const NO_PRESS: &str = "";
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
    /// The looks for the browser: `MAX_LOOKS`.
    turn: Arc<Semaphore>,
    out: Vec<Message>,
    said: HashMap<&'static str, Instant>,
}

impl Links {
    pub fn new(bus: Connection, gate: Gate, events: mpsc::Receiver<Event>, tell: mpsc::Sender<Event>) -> Self {
        Self { bus, events, tell, requests: Requests::new(gate), unpressed: HashMap::new(), disks: Arc::default(), turn: Arc::new(Semaphore::new(MAX_LOOKS)), out: Vec::new(), said: HashMap::new() }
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
                    self.log(note);
                }
                match answer.result {
                    Ok((choice, token)) => self.answer(&open.call, DONE, HashMap::from([("choice", Value::from(choice)), ("activation_token", Value::from(token))])),
                    Err(why) => {
                        self.log(why);
                        self.answer(&open.call, CANCELED, HashMap::new())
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
                self.answer(&open.call, ENDED, HashMap::new())?;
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
        let is_web = matches!(options.get("content_type"), Some(Value::Str(kind)) if WEB_LINKS.contains(&kind.as_str()));
        // (The front end gives no id for a program in no sandbox that it cannot name.)
        let is_taken = is_web
            && is_app_id(app)
            && choices.len() <= MAX_CHOICES
            && choices.iter().all(|choice| choice.len() <= MAX_CHOICE)
            && !self.requests.contains(&path)
            && self.requests.len() < MAX_REQUESTS
            && !self.requests.apps().contains(app)
            && self.unpressed.get(app).is_none_or(|since| since.elapsed() >= UNPRESSED_FOR);
        if !is_taken {
            return self.answer(call, CANCELED, HashMap::new());
        }
        let choices = choices.into_iter().map(String::from).collect();
        let work = answer(self.bus.clone(), app.to_owned(), choices, self.disks.clone(), self.turn.clone());
        let (tell, done) = (self.tell.clone(), path.clone());
        let task = tokio::spawn(async move {
            let _ = tell.send(Event::Done(done, serial, work.await)).await;
        });
        // Until it is known that the person pressed: a `Close` may come first.
        self.keep_out(app);
        self.requests.insert(path, Open { serial, app: app.to_owned(), call: call.clone(), _task: Task(task.abort_handle()) });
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
            say(format_args!("opening a web link: {why}"));
        }
    }
}

/// The browser and a token for it, or why not. The compositor is asked first, at once: the press
/// that is meant is the last one as the request comes. With no browser nothing opens, so nothing is
/// lost with the press.
async fn answer(bus: Connection, app: String, choices: Vec<String>, disks: Arc<Disks>, turn: Arc<Semaphore>) -> Answer {
    let token = match tokio::time::timeout(PRESS_WITHIN, press::ask(&bus, &app)).await {
        Ok(Ok(Some(token))) => token,
        Ok(Ok(None)) => return Answer { result: Err(NO_PRESS), note: None },
        _ => return Answer { result: Err("the compositor does not say whether the person pressed anything"), note: None },
    };
    let look = on_a_thread(turn, move || browser(&Places::from_env(), &disks, &choices));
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
