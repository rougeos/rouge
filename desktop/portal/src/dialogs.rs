//! `org.freedesktop.impl.portal.FileChooser`: an app's Open and Save (docs/file-dialogs.md). The
//! portal's front end asks, Files shows the dialog, and this stands in between: it holds every
//! request to one life, so that nobody waits for ever when Files hangs, ends or loses one.
//!
//! Everything about the requests is in one place, changed by one task, in the order the bus has it.
//! That task waits for nothing but the next event: what a disk is asked is on threads of its own.
pub(crate) mod entry;
mod failed;
mod look;
mod parent;
mod request;

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use rouge_bus::{BUS, is_from_bus, send};
use tokio::sync::{Semaphore, mpsc};
use tokio::task::AbortHandle;
use zbus::message::{Builder, Flags, Type};
use zbus::names::OwnedUniqueName;
use zbus::zvariant::{DynamicType, Value};
use zbus::{Connection, Message};

use self::entry::Entry;
use self::failed::{Case, Told};
use self::look::{Answer, Choice, Found, Progress};
use self::parent::Parent;
use self::request::{Kind, Request};
use crate::disks;
use crate::{PATH, say};

pub const CHOOSER: &str = "org.freedesktop.impl.portal.FileChooser";
pub const REQUEST: &str = "org.freedesktop.impl.portal.Request";
/// Who may ask: the portal's front end, and nobody else.
pub const FRONT_END: &str = "org.freedesktop.portal.Desktop";

const FILES: &str = "com.rougeos.Files";
const FILES_PATH: &str = "/com/rougeos/Files";
const FILES_DIALOGS: &str = "com.rougeos.FileDialogs1";
/// Files is quitting and has not begun with the request: the next Files is to be asked.
const ENDING: &str = "com.rougeos.FileDialogs1.Error.Ending";

/// The portal's numbers for how a request ended.
const DONE: u32 = 0;
const CANCELED: u32 = 1;
const ENDED: u32 = 2;

/// From the request to the dialog on the screen, Files' own start included.
const UNTIL_SHOWN: Duration = Duration::from_secs(30);
/// From the person's confirmation to Files' answer.
const UNTIL_HANDED_OVER: Duration = Duration::from_secs(10);
/// Before either of them ends a request, Files is asked once more, whatever it still has to answer.
const LAST_QUESTION: Duration = Duration::from_secs(2);
const BETWEEN_QUESTIONS: Duration = Duration::from_secs(5);
/// How long a Files that says it is ending has for it. Past that it is asked again: a person can
/// take back that they quit it.
const UNTIL_GONE: Duration = Duration::from_secs(5);
/// How long Files may say nothing, or nothing of a request.
const SILENCE: Duration = Duration::from_secs(15);
/// What a new request has while Files is known to hang.
const WHILE_HANGING: Duration = Duration::from_secs(2);
/// How long a look may stand still, and how long it may take, the wait for its turn included.
const LOOK_STILL: Duration = Duration::from_secs(5);
const LOOK: Duration = Duration::from_secs(30);
/// From the request to what the app's entry says, which Files is told with it. Files starts
/// meanwhile. As long as a look may stand still: a disk that takes longer does not answer.
const UNTIL_ENTRY: Duration = LOOK_STILL;
/// All looks at the same time, one for a mount. Each has a thread, and one at a dead disk has it
/// until the disk answers.
const MAX_LOOKS: usize = 4;
/// How often it is asked how far it is.
const BETWEEN_LOOKS: Duration = Duration::from_secs(1);

/// In all. The app's half in Files takes twice as many (`kit_core::file_requests`).
const MAX_REQUESTS: usize = 64;
/// Of these, an app that has one open already gets one more only while so few are open.
const MAX_REQUESTS_SHARED: usize = 16;
const MAX_REQUESTS_OF_ONE: usize = 8;
/// An app may ask this often: some at a stroke, and then one in this time.
const AT_A_STROKE: u32 = 4;
const ONE_IN: Duration = Duration::from_secs(1);
/// So many apps are counted each by itself.
const MAX_APPS: usize = 64;
/// How many entries are read at the same time; the next one waits its turn. Each holds a thread while
/// its disk does not answer.
const MAX_ENTRIES: usize = 4;
/// The same trouble is said once in this time.
const SAID_ONCE_IN: Duration = Duration::from_secs(10);

/// What the dialogs' task waits for.
#[derive(Debug)]
pub enum Event {
    /// The front end calls.
    Called(Message),
    /// One of `FRONT_END` and `FILES` has changed hands.
    Named(&'static str, Option<String>),
    /// The answer to a call of the dialogs' own, by the call's number.
    Answered(Call, u32, Message),
    /// A look has ended.
    Looked(u64, Result<Found, &'static str>),
    /// The entry of a request's app has been read.
    Entry(u64, Entry),
    /// The compositor has been asked which window a request's dialog goes over.
    Over(u64, Option<Parent>),
    /// What was chosen is held: these are the addresses to answer with, and the ticket of the hold. None:
    /// its drive was closed meanwhile and could not be had again.
    Held(u64, Option<(Vec<String>, Option<u64>)>),
}

/// What decides, where a message is read, whether it comes to the dialogs. It knows who may ask and
/// whose answers are waited for, as of the message before: so nobody else's comes into their queue.
#[derive(Debug, Clone, Default)]
pub struct Gate(Arc<Mutex<Expected>>);

#[derive(Debug, Default)]
struct Expected {
    front_end: Option<String>,
    /// What waits for an answer, by the call's number, and whose.
    calls: HashMap<u32, (Call, String)>,
}

impl Gate {
    /// None: it is for the bus library, which answers a call it knows nothing of with an error.
    pub fn admit(&self, message: &Message) -> Option<Event> {
        let header = message.header();
        let sender = header.sender().map(|sender| sender.as_str());
        let mut expected = self.lock();
        match message.message_type() {
            Type::MethodCall => {
                let is_ours = [CHOOSER, REQUEST].contains(&header.interface()?.as_str());
                (is_ours && sender.is_some() && sender == expected.front_end.as_deref()).then(|| Event::Called(message.clone()))
            }
            Type::Signal if is_from_bus(message) && header.member()? == "NameOwnerChanged" => {
                let body = message.body();
                let (name, _, owner) = body.deserialize::<(&str, &str, &str)>().ok()?;
                let name = [FRONT_END, FILES].into_iter().find(|known| *known == name)?;
                let owner = (!owner.is_empty()).then(|| owner.to_owned());
                if name == FRONT_END {
                    expected.front_end.clone_from(&owner);
                }
                Some(Event::Named(name, owner))
            }
            Type::MethodReturn | Type::Error => {
                let serial = header.reply_serial()?.get();
                // The bus answers for who is gone. Nobody else answers for another.
                let (call, _) = expected.calls.get(&serial).filter(|(_, whose)| is_from_bus(message) || sender == Some(whose))?;
                let call = *call;
                expected.calls.remove(&serial);
                if call == Call::OwnerOf(FRONT_END) {
                    expected.front_end = owner(message);
                }
                Some(Event::Answered(call, serial, message.clone()))
            }
            Type::Signal => None,
        }
    }

    /// Who the front end is, as of the last message.
    pub fn front_end(&self) -> Option<String> {
        self.lock().front_end.clone()
    }

    /// Said before the call is sent.
    fn expect(&self, serial: u32, call: Call, whose: &str) {
        self.lock().calls.insert(serial, (call, whose.into()));
    }

    /// Their answers are not waited for any more.
    fn forget(&self, is_over: impl Fn(u32, Call) -> bool) {
        self.lock().calls.retain(|serial, (call, _)| !is_over(*serial, *call));
    }

    fn lock(&self) -> MutexGuard<'_, Expected> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Who has a name, by the bus's answer. An error says that nobody has.
fn owner(answer: &Message) -> Option<String> {
    (answer.message_type() == Type::MethodReturn).then(|| answer.body().deserialize().ok()).flatten()
}

/// What an answer is to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    /// Following who holds a name.
    Follow,
    OwnerOf(&'static str),
    Start,
    Alive,
    Choose(u64),
}

/// The program that shows the dialogs, as far as it is known.
#[derive(Debug, Default)]
struct Files {
    /// The connection that has its name.
    owner: Option<String>,
    /// It has answered `Alive`, so it takes requests.
    is_ready: bool,
    /// When it said that it is ending. Another one is waited for.
    ending: Option<Instant>,
    is_starting: bool,
    /// The questions that it has not answered yet, the oldest first: each one's call, and when.
    asked: Vec<(u32, Instant)>,
    answered: Option<Instant>,
}

impl Files {
    /// When its silence is too long. The question then stays open: so this is over as soon as it
    /// answers, or another one has its name.
    fn silent_at(&self) -> Option<Instant> {
        self.asked.first().map(|(_, asked)| after(*asked, if self.is_ready { SILENCE } else { UNTIL_SHOWN }))
    }

    fn hangs(&self, now: Instant) -> bool {
        self.silent_at().is_some_and(|at| at <= now)
    }
}

#[derive(Debug)]
enum Stage {
    /// Files is not ready.
    Waiting,
    Asked(Asked),
    /// Files has answered. The choice is here until it is its turn.
    Looking { choice: Option<Choice>, end: Instant },
    /// What was chosen is looked at, and its drive is being held (disks.rs).
    Holding { is_writable: bool },
}

/// What is known of the asking app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum About {
    /// Its entry waits to be read.
    Nothing,
    BeingRead,
    Known(Entry),
}

/// The window that the compositor is asked for where the app named none.
#[derive(Debug)]
enum Over {
    /// Until then, and no longer than the request is there: whatever ends this ends the lookup.
    Asking { until: Instant, _lookup: Lookup },
    /// What it said, kept until the request ends: then the handle is withdrawn.
    Known { _held: Option<Parent> },
}

/// The task that asks, stopped when this goes.
#[derive(Debug)]
struct Lookup(AbortHandle);

impl Drop for Lookup {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// A thread that looks at a disk, also when nobody waits for it any more.
#[derive(Debug)]
struct Look {
    mount: u64,
    progress: Arc<Progress>,
    /// How far it was, and since when.
    done: u32,
    since: Instant,
}

impl Look {
    fn is_stuck(&self, now: Instant) -> bool {
        after(self.since, LOOK_STILL) <= now
    }
}

/// Where Files is with a request, by the numbers it says it with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum At {
    /// The dialog is not on the screen yet.
    Preparing,
    /// The person has the dialog.
    Person,
    /// The dialog has closed, and the answer is on its way.
    HandingOver,
}

impl At {
    /// A number of a later version says nothing yet that would end the wait for the dialog.
    fn read(number: u32) -> Self {
        match number {
            1 => Self::Person,
            2 => Self::HandingOver,
            _ => Self::Preparing,
        }
    }
}

/// Files has the request.
#[derive(Debug)]
struct Asked {
    /// The connection that has it, also when Files' name is another one's by now.
    owner: String,
    /// When it last said so.
    listed: Instant,
    at: At,
    /// Unless the person has it: until when.
    until: Instant,
    /// Files has been asked for the last time.
    is_last: bool,
    /// Files has said that the person confirmed.
    has_chosen: bool,
}

#[derive(Debug)]
struct Open {
    request: Request,
    /// The front end's answer, sent when the request ends.
    answer: Builder<'static>,
    started: Instant,
    /// The Files that may go while this waits: the one that was there already as it came, or that
    /// has said it is ending. The next one is asked then.
    old_files: Option<String>,
    about: About,
    over: Over,
    stage: Stage,
    /// The filter that was in use, and whether the app may save what was chosen: once Files has
    /// answered.
    filter: Option<u32>,
    may_save: bool,
}

pub struct Dialogs {
    connection: Connection,
    events: mpsc::Receiver<Event>,
    /// For the threads.
    tell: mpsc::Sender<Event>,
    front_end: Option<String>,
    files: Files,
    requests: HashMap<u64, Open>,
    last: u64,
    /// Makes an id one that no earlier run of this program has used.
    run: u64,
    gate: Gate,
    out: Vec<Message>,
    apps: Apps,
    /// By the request each is for.
    looks: HashMap<u64, Look>,
    entries: Vec<PathBuf>,
    /// One more for each that is being read.
    entries_read: Arc<()>,
    /// What the person sees as Home: one folder in the account's own (D25).
    files_folder: PathBuf,
    /// What was said a moment ago, and of which app.
    said: HashMap<(&'static str, String), Instant>,
    /// The turns of the lookups of windows (parent.rs).
    lookups: Arc<Semaphore>,
    /// Told what an app is given, so that a drive is held for it at once (disks.rs).
    disks: mpsc::Sender<disks::Event>,
    /// What the desktop is told of a dialog that failed.
    told: Told,
}

type Failure = Box<dyn std::error::Error>;

impl Dialogs {
    /// Ready to be asked: it knows who the front end is, and who Files.
    pub async fn new(
        connection: Connection, gate: Gate, events: mpsc::Receiver<Event>, tell: mpsc::Sender<Event>, disks: mpsc::Sender<disks::Event>,
        told: Option<PathBuf>,
    ) -> Result<Self, Failure> {
        let run = RandomState::new().hash_one(0);
        let mut dialogs = Self {
            connection,
            events,
            tell,
            front_end: None,
            files: Files::default(),
            requests: HashMap::new(),
            last: 0,
            run,
            gate,
            out: Vec::new(),
            apps: Apps::default(),
            looks: HashMap::new(),
            entries: entry::folders(),
            entries_read: Arc::new(()),
            files_folder: entry::account().join(kit_core::opens::FILES_FOLDER),
            said: HashMap::new(),
            lookups: Arc::new(Semaphore::new(parent::LOOKUPS)),
            disks,
            told: Told::new(told, run),
        };
        for name in [FRONT_END, FILES] {
            // First followed and then asked for: a change between the two is told.
            let rule = format!("type='signal',sender='{BUS}',interface='{BUS}',member='NameOwnerChanged',arg0='{name}'");
            dialogs.ask_bus(Call::Follow, "AddMatch", &rule)?;
            dialogs.ask_bus(Call::OwnerOf(name), "GetNameOwner", &name)?;
        }
        let mut unknown = 4_u32;
        while unknown > 0 {
            send(&dialogs.connection, &mut dialogs.out).await?;
            let Some(event) = dialogs.events.recv().await else { return Err("the bus says nothing any more".into()) };
            if matches!(event, Event::Answered(Call::Follow | Call::OwnerOf(_), ..)) {
                unknown = unknown.saturating_sub(1);
            }
            dialogs.take(event, Instant::now())?;
        }
        Ok(dialogs)
    }

    /// Returns only when it cannot go on, and says why.
    pub async fn run(mut self) -> String {
        loop {
            if let Err(error) = self.step().await {
                return format!("the file dialogs ended: {error}");
            }
        }
    }

    async fn step(&mut self) -> Result<(), Failure> {
        let next = self.keep_time(Instant::now())?;
        send(&self.connection, &mut self.out).await?;
        let event = match next {
            Some(next) => tokio::time::timeout_at(next.into(), self.events.recv()).await,
            None => Ok(self.events.recv().await),
        };
        match event {
            Err(_) => self.go_on(Instant::now()),
            Ok(Some(event)) => self.take(event, Instant::now()),
            Ok(None) => Err("nothing more is heard of the bus".into()),
        }
    }

    fn take(&mut self, event: Event, now: Instant) -> Result<(), Failure> {
        match event {
            Event::Called(message) => self.called(&message, now)?,
            Event::Named(name, owner) => self.has_name(name, owner, now)?,
            Event::Answered(call, serial, message) => self.answered(call, serial, &message, now)?,
            Event::Looked(id, found) => self.looked(id, found, now)?,
            Event::Entry(id, entry) => self.learned(id, entry, now),
            Event::Over(id, parent) => self.parent_told(id, parent, now),
            Event::Held(id, uris) => self.held(id, uris, now)?,
        }
        self.go_on(now)
    }

    // ---- What the front end asks.

    fn called(&mut self, call: &Message, now: Instant) -> zbus::Result<()> {
        let header = call.header();
        let path = header.path().map(|path| path.as_str()).unwrap_or_default();
        let member = header.member().map(|name| name.as_str()).unwrap_or_default();
        if header.interface().is_some_and(|name| name == REQUEST) {
            if member != "Close" {
                return self.refuse(call, "org.freedesktop.DBus.Error.UnknownMethod", "No such method");
            }
            // Answered also when it has ended already: the two can cross. (And when it is one to keep the
            // screen on, which awake.rs ends.)
            self.out.push(answer(call, &())?);
            let ids: Vec<u64> = self.requests.iter().filter(|(_, open)| open.request.handle == path).map(|(id, _)| *id).collect();
            return ids.into_iter().try_for_each(|id| self.end(id, ENDED));
        }
        let kind = match member {
            _ if path != PATH => return self.refuse(call, "org.freedesktop.DBus.Error.UnknownObject", "No such object"),
            "OpenFile" => Kind::OpenFiles,
            "SaveFile" => Kind::Save,
            "SaveFiles" => return self.turn_away(call, "", "several names to save are not served yet", now),
            _ => return self.refuse(call, "org.freedesktop.DBus.Error.UnknownMethod", "No such method"),
        };
        match Request::read(kind, call) {
            Err(reason) => self.turn_away(call, "", reason, now),
            Ok(request) if !self.apps.may_ask(&request.asker(), now) => self.turn_away(call, &request.app, "it asks too often", now),
            Ok(request) if self.is_full(&request) => self.turn_away(call, &request.app, "too many dialogs at the same time", now),
            Ok(request) => {
                self.begin(request, Message::method_return(&header)?, now);
                Ok(())
            }
        }
    }

    /// Whether there is no room for one more request, of this app or at all.
    fn is_full(&self, request: &Request) -> bool {
        let of_one = self.requests.values().filter(|open| open.request.app == request.app).count();
        // A path stands for one request. The front end sees to it, and nothing here rests on that.
        let is_known = self.requests.values().any(|open| open.request.handle == request.handle);
        is_known || !has_room(self.requests.len(), of_one)
    }

    fn begin(&mut self, request: Request, answer: Builder<'static>, now: Instant) {
        self.last = self.last.wrapping_add(1);
        let id = self.last;
        // Only an Open asks what the app may do with a file, and without an id there is no entry.
        let is_asked = request.kind != Kind::Save && !request.app.is_empty();
        let about = if is_asked { About::Nothing } else { About::Known(Entry::Free) };
        let old_files = self.files.owner.clone();
        // At once: the person is still where they asked from.
        let over = if request.needs_parent() {
            let (bus, turns, tell, app, caller) = (self.connection.clone(), self.lookups.clone(), self.tell.clone(), request.app.clone(), request.caller());
            let lookup = tokio::spawn(async move {
                let parent = parent::ask(&bus, &turns, &app, caller.as_deref()).await;
                let _ = tell.send(Event::Over(id, parent)).await;
            });
            Over::Asking { until: after(now, parent::ASK_WITHIN), _lookup: Lookup(lookup.abort_handle()) }
        } else {
            Over::Known { _held: None }
        };
        self.requests.insert(id, Open { request, answer, started: now, old_files, about, over, stage: Stage::Waiting, filter: None, may_save: false });
    }

    /// Reads the entries that wait for it, the oldest request's first. One that is not read in time is
    /// waited for no longer.
    fn read_entries(&mut self, now: Instant) {
        let mut waiting: Vec<(u64, bool)> = self.requests.iter().filter(|(_, open)| !matches!(open.about, About::Known(_))).map(|(id, open)| (*id, after(open.started, UNTIL_ENTRY) <= now)).collect();
        waiting.sort_unstable();
        for (id, is_late) in waiting {
            if is_late {
                self.learned(id, Entry::Unreadable, now);
                continue;
            }
            let Some(open) = self.requests.get_mut(&id).filter(|open| open.about == About::Nothing) else { continue };
            if Arc::strong_count(&self.entries_read) > MAX_ENTRIES {
                continue;
            }
            open.about = About::BeingRead;
            let (tell, folders, files, under_way, app) = (self.tell.clone(), self.entries.clone(), self.files_folder.clone(), self.entries_read.clone(), open.request.app.clone());
            let until = after(open.started, UNTIL_ENTRY);
            let begun = thread("entry").spawn(move || {
                let entry = entry::read(&app, &folders, &files, until);
                drop(under_way);
                let _ = tell.blocking_send(Event::Entry(id, entry));
            });
            if begun.is_err() {
                self.learned(id, Entry::Unreadable, now);
            }
        }
    }

    /// What decides the app's right is known now, and stays: Files can be asked.
    fn learned(&mut self, id: u64, entry: Entry, now: Instant) {
        let Some(open) = self.requests.get_mut(&id).filter(|open| !matches!(open.about, About::Known(_))) else { return };
        open.about = About::Known(entry);
        match entry {
            Entry::Sandboxed => open.request.offer_access(),
            Entry::Unreadable => {
                let app = open.request.app.clone();
                self.say_once(("neither its installed entry nor Flatpak says in time what it may do: it can only read what is chosen", app.clone()), &app, now);
            }
            Entry::Shows | Entry::Free => {}
        }
    }

    /// Which window the dialog goes over, or none. For a request that has ended meanwhile, or waits no
    /// longer, the answer is dropped, and with it the handle.
    fn parent_told(&mut self, id: u64, parent: Option<Parent>, now: Instant) {
        let Some(open) = self.requests.get_mut(&id) else { return };
        if !matches!(&open.over, Over::Asking { until, .. } if now < *until) {
            return;
        }
        if let Some(parent) = &parent {
            open.request.set_parent(&parent.handle);
        }
        open.over = Over::Known { _held: parent };
    }

    /// Those that have waited long enough for the compositor go on with no parent.
    fn stop_asking(&mut self, now: Instant) {
        for open in self.requests.values_mut() {
            if matches!(&open.over, Over::Asking { until, .. } if *until <= now) {
                open.over = Over::Known { _held: None };
            }
        }
    }

    // ---- What Files and the bus answer.

    fn answered(&mut self, call: Call, serial: u32, message: &Message, now: Instant) -> Result<(), Failure> {
        let is_error = message.message_type() == Type::Error;
        match call {
            Call::Follow if is_error => return Err("the bus does not say who holds which name".into()),
            Call::Follow => {}
            Call::OwnerOf(name) => self.has_name(name, owner(message), now)?,
            Call::Start => {
                self.files.is_starting = false;
                // Without an error its name comes, or has come.
                if is_error {
                    self.end_waiting("Files cannot be started", now)?;
                }
            }
            Call::Alive => self.is_alive(message, serial, now)?,
            Call::Choose(id) => self.chose(id, message, now)?,
        }
        Ok(())
    }

    fn is_alive(&mut self, message: &Message, serial: u32, now: Instant) -> zbus::Result<()> {
        // An older question, whose answer came behind a newer one's, or one to an earlier Files.
        let Some(place) = self.files.asked.iter().position(|(asked, _)| *asked == serial) else { return Ok(()) };
        let known: Vec<u32> = self.files.asked.drain(..=place).map(|(asked, _)| asked).collect();
        self.gate.forget(|serial, _| known.contains(&serial));
        self.files.answered = Some(now);
        let owner = self.files.owner.clone().unwrap_or_default();
        let says_ending = message.header().error_name().is_some_and(|error| error == ENDING);
        let listed = match message.body().deserialize::<Vec<(String, u32)>>() {
            Ok(listed) => {
                self.files.is_ready = true;
                listed
            }
            // The bus says so when it has gone, and tells of its name by itself.
            Err(_) if has_gone(message) => return Ok(()),
            // What waits goes to the next one, and what it has gets an answer of its own.
            Err(_) if says_ending || self.files.ending.is_some() => {
                if says_ending {
                    self.is_ending(message, now);
                }
                Vec::new()
            }
            Err(_) => return self.end_waiting("Files shows no dialogs for other apps", now),
        };
        let listed: HashMap<String, u32> = listed.into_iter().take(MAX_REQUESTS.saturating_mul(2)).collect();
        let mut lost = Vec::new();
        for (id, open) in &mut self.requests {
            let Stage::Asked(asked) = &mut open.stage else { continue };
            // It says nothing of what an earlier Files has.
            if asked.owner != owner {
                continue;
            }
            match listed.get(&name(self.run, *id)).map(|number| At::read(*number)) {
                Some(at) => {
                    if at == At::HandingOver && asked.at != at {
                        (asked.until, asked.is_last) = (after(now, UNTIL_HANDED_OVER), false);
                    }
                    asked.has_chosen |= at == At::HandingOver;
                    (asked.listed, asked.at) = (now, at);
                }
                None if after(asked.listed, SILENCE) <= now => lost.push(*id),
                None => {}
            }
        }
        for id in lost {
            self.fail(id, "Files has lost the request", now)?;
        }
        // A dialog that nobody waits for: its `Close` was lost, or came before the dialog.
        for other in listed.into_keys() {
            if !self.requests.iter().any(|(id, open)| matches!(open.stage, Stage::Asked(_)) && name(self.run, *id) == other) {
                self.out.push(to_files(&owner, "Close", true, &other)?);
            }
        }
        Ok(())
    }

    /// Files says that it is quitting, to whatever it was asked: what waits goes to the next one.
    fn is_ending(&mut self, message: &Message, now: Instant) {
        // It may have lost its name by now, to the next one, which says so for itself.
        if message.header().sender().map(|sender| sender.as_str()) != self.files.owner.as_deref() {
            return;
        }
        self.files.ending = Some(now);
        for open in self.requests.values_mut().filter(|open| matches!(open.stage, Stage::Waiting)) {
            open.old_files.clone_from(&self.files.owner);
        }
    }

    fn chose(&mut self, id: u64, message: &Message, now: Instant) -> zbus::Result<()> {
        let Some(open) = self.requests.get_mut(&id) else { return Ok(()) };
        let Stage::Asked(asked) = &open.stage else { return Ok(()) };
        if message.message_type() == Type::Error {
            let header = message.header();
            let error = header.error_name().map(|name| name.as_str()).unwrap_or_default();
            let is_ending = error == ENDING && asked.at == At::Preparing;
            if is_ending || (has_gone(message) && !error.ends_with(".NoReply")) {
                open.stage = Stage::Waiting;
                if is_ending {
                    self.is_ending(message, now);
                }
                return Ok(());
            }
            // Nothing for the desktop to say: Files is well, and either does not serve what the app
            // asks or was quit by the person.
            if error == ENDING || error.ends_with(".NotSupported") {
                self.log(id, "Files does not show this kind of dialog, or was quit", now);
                return self.finish(id, ENDED, HashMap::new());
            }
            let reason = match error.rsplit('.').next() {
                Some("NoReply") => "Files ended",
                _ => "Files could not show the dialog, or hand over the choice",
            };
            return self.drop_with(id, reason, now);
        }
        let Ok((outcome, answer)) = message.body().deserialize::<(String, Answer)>() else {
            return self.drop_with(id, "Files' answer is not as agreed", now);
        };
        match outcome.as_str() {
            "chosen" => {
                if let Stage::Asked(asked) = &mut open.stage {
                    asked.has_chosen = true;
                }
            }
            "canceled" => return self.finish(id, CANCELED, HashMap::new()),
            _ => return self.drop_with(id, "Files' answer is not as agreed", now),
        }
        open.filter = answer.filter;
        // Where the choice was offered, no answer to it, or one that is not known, is reading only.
        open.may_save = match open.about {
            About::Known(Entry::Sandboxed) => answer.access.as_deref() == Some("save"),
            About::Known(Entry::Free) => true,
            _ => false,
        };
        let choice = match Choice::read(answer, open.request.kind, open.request.allows_several) {
            Ok(choice) => choice,
            Err(reason) => return self.drop_with(id, reason, now),
        };
        open.stage = Stage::Looking { choice: Some(choice), end: after(now, LOOK) };
        Ok(())
    }

    fn looked(&mut self, id: u64, found: Result<Found, &'static str>, now: Instant) -> zbus::Result<()> {
        self.looks.remove(&id);
        // A request that ended meanwhile has nobody to tell.
        let Some(open) = self.requests.get_mut(&id) else { return Ok(()) };
        match found {
            Ok(found) => {
                open.stage = Stage::Holding { is_writable: found.is_writable };
                let (disks, tell, app) = (self.disks.clone(), self.tell.clone(), open.request.app.clone());
                // A file to be saved need not be there yet.
                let may_be_new = open.request.kind == Kind::Save;
                // Not waited for here: a closed volume takes a moment to open.
                tokio::spawn(async move {
                    let uris = disks::hold_chosen(disks, disks::SOCKET.into(), app, found.uris, may_be_new).await;
                    let _ = tell.send(Event::Held(id, uris)).await;
                });
                Ok(())
            }
            Err(reason) => self.drop_with(id, reason, now),
        }
    }

    fn held(&mut self, id: u64, chosen: Option<(Vec<String>, Option<u64>)>, now: Instant) -> zbus::Result<()> {
        let is_waited_for = self.requests.get(&id).and_then(|open| match open.stage {
            Stage::Holding { is_writable } => Some((is_writable, open)),
            _ => None,
        });
        // The request has ended meanwhile: the app is given nothing, and nothing stays held.
        let Some((is_writable, open)) = is_waited_for else {
            if let Some((_, Some(ticket))) = chosen {
                self.tell_disks(disks::Event::Left(ticket));
            }
            return Ok(());
        };
        let Some((uris, ticket)) = chosen else { return self.drop_with(id, "the drive with the chosen files was closed", now) };
        let results = open.request.results(uris, is_writable && open.may_save, open.filter);
        self.finish(id, DONE, results)?;
        // The app has them: held until it is seen, or as long as it runs.
        if let Some(ticket) = ticket {
            self.tell_disks(disks::Event::Handed(ticket, Vec::new()));
        }
        Ok(())
    }

    /// Without a wait here: the keeper may be at something.
    fn tell_disks(&self, event: disks::Event) {
        let disks = self.disks.clone();
        tokio::spawn(async move { drop(disks.send(event).await) });
    }

    // ---- Who holds which name.

    fn has_name(&mut self, name: &str, owner: Option<String>, now: Instant) -> zbus::Result<()> {
        if name == FRONT_END {
            if self.front_end != owner {
                // Whoever has the name now did not ask for these, and nobody else can be answered.
                let ids: Vec<u64> = self.requests.keys().copied().collect();
                ids.into_iter().try_for_each(|id| self.end(id, ENDED))?;
                self.front_end = owner;
            }
            return Ok(());
        }
        if self.files.owner == owner {
            return Ok(());
        }
        let is_starting = self.files.is_starting;
        let gone = std::mem::replace(&mut self.files, Files { owner, is_starting, ..Files::default() });
        self.gate.forget(|_, call| call == Call::Alive);
        let was_ready = gone.is_ready;
        let Some(gone) = gone.owner else { return Ok(()) };
        let mut failed = Vec::new();
        for (id, open) in &mut self.requests {
            match &mut open.stage {
                // It goes to the next one, but not for ever: not to one that ends at each start. What
                // waits while this one takes requests waits for its app's entry.
                Stage::Waiting if open.old_files.take().as_ref() != Some(&gone) && !was_ready => failed.push(*id),
                // The bus answers for it as it goes. One that only gave its name away has a moment.
                Stage::Asked(asked) if asked.owner == gone => {
                    (asked.is_last, asked.until) = (true, after(now, LAST_QUESTION));
                    if asked.at == At::Person {
                        asked.at = At::HandingOver;
                    }
                }
                _ => {}
            }
        }
        failed.into_iter().try_for_each(|id| self.fail(id, "Files ended as it started", now))
    }

    // ---- What follows from all of it.

    fn go_on(&mut self, now: Instant) -> Result<(), Failure> {
        self.read_entries(now);
        self.stop_asking(now);
        self.begin_looks(now)?;
        self.begin_dialogs(now)?;
        Ok(())
    }

    /// The looks whose turn it is. What waits behind one that gets on waits, and `run_out` ends what
    /// waits behind one that does not.
    fn begin_looks(&mut self, now: Instant) -> zbus::Result<()> {
        let mut waiting: Vec<u64> = self.requests.iter().filter(|(_, open)| matches!(open.stage, Stage::Looking { choice: Some(_), .. })).map(|(id, _)| *id).collect();
        waiting.sort_unstable();
        for id in waiting {
            let Some(Open { stage: Stage::Looking { choice: slot, .. }, .. }) = self.requests.get_mut(&id) else { continue };
            let Some(choice) = slot.take_if(|choice| self.looks.len() < MAX_LOOKS && !self.looks.values().any(|look| look.mount == choice.mount)) else { continue };
            let look = Look { mount: choice.mount, progress: Arc::default(), done: 0, since: now };
            match look_at(id, choice, look.progress.clone(), self.files_folder.clone(), self.tell.clone()) {
                Ok(()) => drop(self.looks.insert(id, look)),
                Err(_) => self.drop_with(id, "there is no thread for the look", now)?,
            }
        }
        Ok(())
    }

    /// Starts Files, asks it, and hands it the requests that wait, each once its app is known.
    fn begin_dialogs(&mut self, now: Instant) -> zbus::Result<()> {
        let mut waiting: Vec<u64> = self.requests.iter().filter(|(_, open)| matches!(open.stage, Stage::Waiting)).map(|(id, _)| *id).collect();
        if waiting.is_empty() {
            return Ok(());
        }
        let Some(owner) = self.files.owner.clone() else {
            if !self.files.is_starting {
                self.files.is_starting = true;
                self.ask_bus(Call::Start, "StartServiceByName", &(FILES, 0_u32))?;
            }
            return Ok(());
        };
        if self.files.ending.is_some_and(|ending| after(ending, UNTIL_GONE) > now) {
            return Ok(());
        }
        self.files.ending = None;
        if self.files.is_ready && !self.files.hangs(now) {
            waiting.retain(|id| self.requests.get(id).is_some_and(|open| matches!(open.about, About::Known(_)) && matches!(open.over, Over::Known { .. })));
            if waiting.is_empty() {
                return Ok(());
            }
            waiting.sort_unstable();
            for id in waiting {
                let Some(open) = self.requests.get_mut(&id) else { continue };
                let (kind, details) = open.request.for_files();
                let message = to_files(&owner, "Choose", false, &(name(self.run, id), kind, details))?;
                let until = after(open.started, UNTIL_SHOWN);
                open.stage = Stage::Asked(Asked { owner: owner.clone(), listed: now, at: At::Preparing, until, is_last: false, has_chosen: false });
                self.gate.expect(message.primary_header().serial_num().get(), Call::Choose(id), &owner);
                self.out.push(message);
            }
        }
        // Behind the requests: its answer is the first that can name them.
        if self.files.asked.is_empty() { self.ask_files(now) } else { Ok(()) }
    }

    /// The question has no limit of its own: its answer, however late, says that Files is back. So
    /// there is one at a time, and beside it the last ones, one for each request that runs out.
    fn ask_files(&mut self, now: Instant) -> zbus::Result<()> {
        let Some(owner) = self.files.owner.clone() else { return Ok(()) };
        let message = to_files(&owner, "Alive", false, &())?;
        let serial = message.primary_header().serial_num().get();
        self.gate.expect(serial, Call::Alive, &owner);
        self.out.push(message);
        self.files.asked.push((serial, now));
        Ok(())
    }

    /// Ends what has run out, and returns when to look again. With no request there is nothing to
    /// wake for.
    fn keep_time(&mut self, now: Instant) -> zbus::Result<Option<Instant>> {
        self.run_out(now)?;
        if self.requests.is_empty() {
            return Ok(None);
        }
        // What changes with these matters to a request that waits.
        let ending = self.files.ending.map(|ending| after(ending, UNTIL_GONE));
        let mut next: Vec<Instant> = [self.files.silent_at(), ending].into_iter().flatten().filter(|at| *at > now).collect();
        for open in self.requests.values() {
            next.extend((!matches!(open.about, About::Known(_))).then_some(after(open.started, UNTIL_ENTRY)));
            if let Over::Asking { until, .. } = &open.over {
                next.push(*until);
            }
            match &open.stage {
                Stage::Waiting => next.push(self.waits_until(open, now)),
                Stage::Asked(asked) => {
                    next.extend((asked.at != At::Person).then_some(asked.until));
                    if self.files.asked.is_empty() {
                        next.push(after(self.files.answered.unwrap_or(now), BETWEEN_QUESTIONS));
                    }
                }
                Stage::Looking { end, .. } => next.push(after(now, BETWEEN_LOOKS).min(*end)),
                Stage::Holding { .. } => {}
            }
        }
        Ok(next.into_iter().min())
    }

    fn waits_until(&self, open: &Open, now: Instant) -> Instant {
        after(open.started, if self.files.hangs(now) { WHILE_HANGING } else { UNTIL_SHOWN })
    }

    fn run_out(&mut self, now: Instant) -> zbus::Result<()> {
        let is_asked = self.requests.values().any(|open| matches!(open.stage, Stage::Asked(_)));
        let is_time = is_asked && self.files.asked.is_empty() && self.files.answered.is_none_or(|answered| after(answered, BETWEEN_QUESTIONS) <= now);
        for look in self.looks.values_mut() {
            let steps = look.progress.done();
            if steps != look.done {
                (look.done, look.since) = (steps, now);
            }
        }
        let is_full = self.looks.len() >= MAX_LOOKS && self.looks.values().all(|look| look.is_stuck(now));
        let hangs = self.files.hangs(now);
        let (mut failed, mut has_last_question) = (Vec::new(), false);
        for (id, open) in &mut self.requests {
            match &mut open.stage {
                Stage::Asked(_) if hangs => failed.push((*id, "Files does not answer")),
                Stage::Waiting if hangs && after(open.started, WHILE_HANGING) <= now => failed.push((*id, "Files does not answer")),
                Stage::Waiting if after(open.started, UNTIL_SHOWN) <= now => failed.push((*id, "Files did not start in time")),
                Stage::Asked(asked) if asked.at != At::Person && asked.until <= now => {
                    if asked.is_last {
                        failed.push((*id, "Files did not show the dialog, or hand over the choice, in time"));
                    } else {
                        (asked.is_last, asked.until, has_last_question) = (true, after(now, LAST_QUESTION), true);
                    }
                }
                Stage::Looking { choice, end } => {
                    // Its own look, or the one it waits for.
                    let is_stuck = self.looks.iter().any(|(other, look)| look.is_stuck(now) && choice.as_ref().map_or(other == id, |choice| choice.mount == look.mount));
                    if is_stuck || *end <= now {
                        failed.push((*id, "the disk with the chosen files does not answer"));
                    } else if is_full && choice.is_some() {
                        failed.push((*id, "too many disks do not answer"));
                    }
                }
                _ => {}
            }
        }
        // What it was asked before says how it was then, so it is asked again.
        if is_time || has_last_question {
            self.ask_files(now)?;
        }
        failed.into_iter().try_for_each(|(id, reason)| self.fail(id, reason, now))
    }

    // ---- Ends.

    /// It failed, and Files does not know: it is told.
    fn fail(&mut self, id: u64, reason: &'static str, now: Instant) -> zbus::Result<()> {
        self.log(id, reason, now);
        self.tell_desktop(id, now);
        self.end(id, ENDED)
    }

    /// It failed, and Files has ended it already.
    fn drop_with(&mut self, id: u64, reason: &'static str, now: Instant) -> zbus::Result<()> {
        self.log(id, reason, now);
        self.tell_desktop(id, now);
        self.finish(id, ENDED, HashMap::new())
    }

    /// Has the desktop say on the screen that a request got nothing through a fault of Files or of the
    /// handing over. Not for a cancel, and not for what the app brought about: those do not come here.
    fn tell_desktop(&mut self, id: u64, now: Instant) {
        let Some(open) = self.requests.get(&id) else { return };
        let has_chosen = match &open.stage {
            Stage::Waiting => false,
            Stage::Asked(asked) => asked.has_chosen,
            Stage::Looking { .. } | Stage::Holding { .. } => true,
        };
        let app = open.request.app.clone();
        if let Err(error) = self.told.say(&app, Case::of(open.request.kind == Kind::Save, has_chosen))
            && self.said.insert(("the desktop cannot be told", String::new()), now).is_none()
        {
            say(format_args!("the desktop cannot be told of a dialog that failed: {error}"));
        }
    }

    /// Ends what waits for Files, and what this one has. An earlier one still has its moment for what
    /// it has.
    fn end_waiting(&mut self, reason: &'static str, now: Instant) -> zbus::Result<()> {
        let is_its = |open: &Open| match &open.stage {
            Stage::Waiting => true,
            Stage::Asked(asked) => Some(&asked.owner) == self.files.owner.as_ref(),
            Stage::Looking { .. } | Stage::Holding { .. } => false,
        };
        let ids: Vec<u64> = self.requests.iter().filter(|(_, open)| is_its(open)).map(|(id, _)| *id).collect();
        ids.into_iter().try_for_each(|id| self.fail(id, reason, now))
    }

    /// Ends a request that Files may still have.
    fn end(&mut self, id: u64, response: u32) -> zbus::Result<()> {
        if let Some(Open { stage: Stage::Asked(Asked { owner, .. }), .. }) = self.requests.get(&id) {
            self.out.push(to_files(owner, "Close", true, &name(self.run, id))?);
        }
        self.finish(id, response, HashMap::new())
    }

    /// The one end of every request: all that it held goes with it.
    fn finish(&mut self, id: u64, response: u32, results: HashMap<&'static str, Value<'static>>) -> zbus::Result<()> {
        let Some(open) = self.requests.remove(&id) else { return Ok(()) };
        if let Some(look) = self.looks.get(&id) {
            look.progress.stop();
        }
        self.gate.forget(|_, call| call == Call::Choose(id));
        self.out.push(open.answer.build(&(response, results))?);
        Ok(())
    }

    // ---- Words.

    /// A request that is never begun.
    fn turn_away(&mut self, call: &Message, app: &str, reason: &'static str, now: Instant) -> zbus::Result<()> {
        // Whoever it is, it is one thing: a program can make up an id for each request.
        self.say_once((reason, String::new()), app, now);
        self.out.push(answer(call, &(ENDED, HashMap::<&str, Value<'_>>::new()))?);
        Ok(())
    }

    fn refuse(&mut self, call: &Message, error: &'static str, words: &'static str) -> zbus::Result<()> {
        self.out.push(Message::error(&call.header(), error)?.build(&words)?);
        Ok(())
    }

    fn log(&mut self, id: u64, reason: &'static str, now: Instant) {
        let app = self.requests.get(&id).map(|open| open.request.app.clone()).unwrap_or_default();
        self.say_once((reason, app.clone()), &app, now);
    }

    /// For the journal: which app got nothing, or less, and why. Each thing is said once in a while, for
    /// an app can bring some of it about as often as it likes. Its id may hold any letter: they are
    /// written so that they are one line.
    fn say_once(&mut self, what: (&'static str, String), app: &str, now: Instant) {
        self.said.retain(|_, said| after(*said, SAID_ONCE_IN) > now);
        if self.said.contains_key(&what) {
            return;
        }
        say(format_args!("a file dialog of the app {app:?}: {}", what.0));
        self.said.insert(what, now);
    }

    fn ask_bus(&mut self, call: Call, member: &'static str, body: &(impl serde::Serialize + DynamicType)) -> zbus::Result<()> {
        let message = Message::method_call("/org/freedesktop/DBus", member)?.destination(BUS)?.interface(BUS)?.build(body)?;
        self.gate.expect(message.primary_header().serial_num().get(), call, BUS);
        self.out.push(message);
        Ok(())
    }
}

/// What Files calls a request.
fn name(run: u64, id: u64) -> String {
    format!("{run:016x}-{id}")
}

/// A call to one connection of Files' and never to its name: it starts nothing.
fn to_files(owner: &str, member: &'static str, is_unanswered: bool, body: &(impl serde::Serialize + DynamicType)) -> zbus::Result<Message> {
    let owner = OwnedUniqueName::try_from(owner)?;
    let mut call = Message::method_call(FILES_PATH, member)?.destination(owner)?.interface(FILES_DIALOGS)?.with_flags(Flags::NoAutoStart)?;
    if is_unanswered {
        call = call.with_flags(Flags::NoReplyExpected)?;
    }
    call.build(body)
}

/// Whether the bus answers for who is no longer there.
fn has_gone(answer: &Message) -> bool {
    let header = answer.header();
    let error = header.error_name().and_then(|name| name.as_str().strip_prefix("org.freedesktop.DBus.Error."));
    is_from_bus(answer) && error.is_some_and(|error| ["NoReply", "ServiceUnknown", "NameHasNoOwner"].contains(&error))
}

fn answer(call: &Message, body: &(impl serde::Serialize + DynamicType)) -> zbus::Result<Message> {
    Message::method_return(&call.header())?.build(body)
}

fn thread(name: &str) -> std::thread::Builder {
    std::thread::Builder::new().name(name.into()).stack_size(256 * 1024)
}

fn look_at(id: u64, choice: Choice, progress: Arc<Progress>, files: PathBuf, tell: mpsc::Sender<Event>) -> std::io::Result<()> {
    thread("look").spawn(move || {
        let found = choice.look(&progress, &files);
        let _ = tell.blocking_send(Event::Looked(id, found));
    })?;
    Ok(())
}

/// Whether an app that has `of_one` requests open gets one more, with `all` open: one that has none does
/// while there is any room, whatever the others have.
fn has_room(all: usize, of_one: usize) -> bool {
    let most = if of_one == 0 { MAX_REQUESTS } else { MAX_REQUESTS_SHARED };
    all < most && of_one < MAX_REQUESTS_OF_ONE
}

/// Later than any time that is waited for here, it is that time itself.
fn after(start: Instant, time: Duration) -> Instant {
    start.checked_add(time).unwrap_or(start)
}

/// How often each app has asked. A program without an id is counted by its connection to the bus
/// (`Request::asker`).
#[derive(Debug, Default)]
struct Apps(HashMap<String, Instant>);

impl Apps {
    /// Each request moves an app's time on by one step. It may be some steps ahead, and no more.
    fn may_ask(&mut self, app: &str, now: Instant) -> bool {
        self.0.retain(|_, time| *time > now);
        // Only a program outside a sandbox can make up ids, or connect again and again. When so many
        // are counted, all new ones count as one, under what is no app's id, and those that were there
        // keep their own.
        let app = if self.0.contains_key(app) || self.0.len() < MAX_APPS { app } else { "/" };
        let time = self.0.get(app).copied().unwrap_or(now);
        if time > after(now, ONE_IN.saturating_mul(AT_A_STROKE.saturating_sub(1))) {
            return false;
        }
        self.0.insert(app.into(), after(time, ONE_IN));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_with_no_dialog_open_gets_one_whatever_the_others_have() {
        assert!(has_room(0, 0) && has_room(7, 7) && !has_room(8, 8), "one app by itself");
        assert!(has_room(15, 1) && !has_room(16, 1), "one more, beside others");
        assert!(has_room(16, 0) && has_room(63, 0) && !has_room(64, 0), "its first");
    }

    #[test]
    fn made_up_apps_do_not_keep_out_the_others() {
        let (mut apps, now) = (Apps::default(), Instant::now());
        assert!(apps.may_ask("org.example.Mail", now));
        let served = (0..1000).filter(|number| apps.may_ask(&format!("made.up{number}"), now)).count();
        assert_eq!(served, MAX_APPS - 1 + 4, "each new one by itself, and then all together as one");
        assert!((0..3).all(|_| apps.may_ask("org.example.Mail", now)), "one that was there has its own count");
        assert!(!apps.may_ask("org.example.Mail", now));
        assert!(apps.may_ask("org.example.New", after(now, ONE_IN)));
    }
}
