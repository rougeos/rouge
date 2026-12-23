//! `org.freedesktop.impl.portal.FileChooser`: an app's Open and Save (docs/file-dialogs.md). The
//! portal's front end asks, Files shows the dialog, and this stands in between: it holds every
//! request to one life, so that nobody waits for ever when Files hangs, ends or loses one.
//!
//! Everything about the requests is in one place, changed by one task, in the order the bus has it.
//! That task waits for nothing but the next event: what a disk is asked is on threads of its own.
mod entry;
mod look;
mod request;

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::mpsc;
use zbus::message::{Builder, Flags, Type};
use zbus::names::OwnedUniqueName;
use zbus::zvariant::{DynamicType, Value};
use zbus::{Connection, Message};

use self::look::{Answer, Choice, Found, Progress};
use self::request::{Kind, Request};
use crate::bus::{BUS, Concerns, is_answer, is_from_bus};
use crate::{PATH, say};

const CHOOSER: &str = "org.freedesktop.impl.portal.FileChooser";
const REQUEST: &str = "org.freedesktop.impl.portal.Request";
/// Who may ask: the portal's front end, and nobody else.
const FRONT_END: &str = "org.freedesktop.portal.Desktop";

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
/// How long the bus may take nothing from here. Nothing else goes on meanwhile, so past it the program
/// ends and is started again.
const UNTIL_SENT: Duration = Duration::from_secs(10);
/// How long Files may say nothing, or nothing of a request.
const SILENCE: Duration = Duration::from_secs(15);
/// What a new request has while Files is known to hang.
const WHILE_HANGING: Duration = Duration::from_secs(2);
/// How long a look may stand still, and how long it may take, the wait for its turn included.
const LOOK_STILL: Duration = Duration::from_secs(5);
const LOOK: Duration = Duration::from_secs(30);
/// All looks at the same time, one for a mount. Each has a thread, and one at a dead disk has it
/// until the disk answers.
const MAX_LOOKS: usize = 4;
/// How often it is asked how far it is.
const BETWEEN_LOOKS: Duration = Duration::from_secs(1);

const MAX_REQUESTS: usize = 16;
const MAX_REQUESTS_OF_ONE: usize = 8;
/// An app may ask this often: some at a stroke, and then one in this time.
const AT_A_STROKE: u32 = 4;
const ONE_IN: Duration = Duration::from_secs(1);
/// How many entries are read at the same time. Each holds a thread while its disk does not answer.
const MAX_ENTRIES: usize = 4;
/// The same trouble is said once in this time.
const SAID_ONCE_IN: Duration = Duration::from_secs(10);

/// What the dialogs' task waits for.
#[derive(Debug)]
pub enum Event {
    Bus(Message),
    /// A look has ended.
    Looked(u64, Result<Found, &'static str>),
    /// An app's entry has been read: whether it only shows files.
    Entry(u64, bool),
}

/// Whether a message is for the dialogs. Of what the bus itself answers, the library needs its part
/// too.
pub fn concerns(message: &Message) -> Concerns {
    let header = message.header();
    match message.message_type() {
        Type::MethodCall if header.interface().is_some_and(|name| [CHOOSER, REQUEST].contains(&name.as_str())) => Concerns::Dialogs,
        Type::Signal if is_from_bus(message) && header.member().is_some_and(|name| name == "NameOwnerChanged") => Concerns::Dialogs,
        Type::MethodReturn | Type::Error if is_from_bus(message) => Concerns::Both,
        Type::MethodReturn | Type::Error => Concerns::Dialogs,
        _ => Concerns::Nobody,
    }
}

/// What an answer is to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Call {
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
    stage: Stage,
    /// The filter that was in use, once Files has answered.
    filter: Option<u32>,
    /// None: its entry has not been read yet.
    only_shows: Option<bool>,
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
    /// What waits for an answer, and whose.
    calls: HashMap<u32, (Call, String)>,
    out: Vec<Message>,
    apps: Apps,
    /// By the request each is for.
    looks: HashMap<u64, Look>,
    entries: Vec<PathBuf>,
    entries_read: Arc<()>,
    said: HashMap<&'static str, Instant>,
}

type Failure = Box<dyn std::error::Error>;

impl Dialogs {
    /// Ready to be asked: it knows who the front end is, and who Files.
    pub async fn new(connection: Connection, events: mpsc::Receiver<Event>, tell: mpsc::Sender<Event>) -> Result<Self, Failure> {
        let mut dialogs = Self {
            connection,
            events,
            tell,
            front_end: None,
            files: Files::default(),
            requests: HashMap::new(),
            last: 0,
            run: RandomState::new().hash_one(0),
            calls: HashMap::new(),
            out: Vec::new(),
            apps: Apps::default(),
            looks: HashMap::new(),
            entries: entry::folders(),
            entries_read: Arc::new(()),
            said: HashMap::new(),
        };
        for name in [FRONT_END, FILES] {
            // First followed and then asked for: a change between the two is told.
            let rule = format!("type='signal',sender='{BUS}',interface='{BUS}',member='NameOwnerChanged',arg0='{name}'");
            dialogs.ask_bus(Call::Follow, "AddMatch", &rule)?;
            dialogs.ask_bus(Call::OwnerOf(name), "GetNameOwner", &name)?;
        }
        while dialogs.calls.values().any(|(call, _)| matches!(call, Call::Follow | Call::OwnerOf(_))) {
            dialogs.send().await?;
            let Some(event) = dialogs.events.recv().await else { return Err("the bus says nothing any more".into()) };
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
        self.send().await?;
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

    /// Everything that was written since the last time, in that order.
    async fn send(&mut self) -> Result<(), Failure> {
        let all = async {
            for message in self.out.drain(..) {
                self.connection.send(&message).await?;
            }
            Ok(())
        };
        tokio::time::timeout(UNTIL_SENT, all).await.unwrap_or_else(|_| Err("the bus takes nothing any more".into()))
    }

    fn take(&mut self, event: Event, now: Instant) -> Result<(), Failure> {
        match event {
            Event::Bus(message) if is_answer(&message) => self.answered(&message, now)?,
            Event::Bus(message) if message.message_type() == Type::Signal => self.owner_changed(&message, now)?,
            Event::Bus(message) => self.called(&message, now)?,
            Event::Looked(id, found) => self.looked(id, found)?,
            Event::Entry(id, only_shows) => {
                if let Some(open) = self.requests.get_mut(&id) {
                    open.only_shows = Some(only_shows);
                }
            }
        }
        self.go_on(now)
    }

    // ---- What the front end asks.

    fn called(&mut self, call: &Message, now: Instant) -> zbus::Result<()> {
        let header = call.header();
        let sender = header.sender().map(|sender| sender.as_str());
        if sender.is_none() || sender != self.front_end.as_deref() {
            return self.refuse(call, "org.freedesktop.DBus.Error.AccessDenied", "Only the portal's front end is served");
        }
        let path = header.path().map(|path| path.as_str()).unwrap_or_default();
        let member = header.member().map(|name| name.as_str()).unwrap_or_default();
        if header.interface().is_some_and(|name| name == REQUEST) {
            if member != "Close" {
                return self.refuse(call, "org.freedesktop.DBus.Error.UnknownMethod", "No such method");
            }
            // Answered also when it has ended already: the two can cross.
            self.out.push(answer(call, &())?);
            let ids: Vec<u64> = self.requests.iter().filter(|(_, open)| open.request.handle == path).map(|(id, _)| *id).collect();
            return ids.into_iter().try_for_each(|id| self.end(id, ENDED));
        }
        let kind = match member {
            _ if path != PATH => return self.refuse(call, "org.freedesktop.DBus.Error.UnknownObject", "No such object"),
            "OpenFile" => Kind::Open,
            "SaveFile" => Kind::Save,
            "SaveFiles" => return self.turn_away(call, "several names to save are not served yet", now),
            _ => return self.refuse(call, "org.freedesktop.DBus.Error.UnknownMethod", "No such method"),
        };
        match Request::read(kind, call) {
            Err(reason) => self.turn_away(call, reason, now),
            Ok(request) if !self.apps.may_ask(&request.app, now) => self.turn_away(call, "an app asks too often", now),
            Ok(request) if self.is_full(&request) => self.turn_away(call, "too many dialogs at the same time", now),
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
        self.requests.len() >= MAX_REQUESTS || of_one >= MAX_REQUESTS_OF_ONE || is_known
    }

    fn begin(&mut self, request: Request, answer: Builder<'static>, now: Instant) {
        self.last = self.last.wrapping_add(1);
        let id = self.last;
        let only_shows = match request.kind {
            Kind::Open if !request.app.is_empty() => {
                self.read_entry(id, request.app.clone());
                None
            }
            _ => Some(false),
        };
        let old_files = self.files.owner.clone();
        self.requests.insert(id, Open { request, answer, started: now, old_files, stage: Stage::Waiting, filter: None, only_shows });
    }

    /// When it cannot be read now, it stays unread, and the app gets its files to read only.
    fn read_entry(&self, id: u64, app: String) {
        if Arc::strong_count(&self.entries_read) > MAX_ENTRIES {
            return;
        }
        let (tell, folders, under_way) = (self.tell.clone(), self.entries.clone(), self.entries_read.clone());
        let _ = thread("entry").spawn(move || {
            let only_shows = entry::only_shows(&app, &folders);
            drop(under_way);
            let _ = tell.blocking_send(Event::Entry(id, only_shows));
        });
    }

    // ---- What Files and the bus answer.

    fn answered(&mut self, message: &Message, now: Instant) -> Result<(), Failure> {
        let header = message.header();
        let Some(serial) = header.reply_serial().map(|serial| serial.get()) else { return Ok(()) };
        let Some((call, whose)) = self.calls.get(&serial).cloned() else { return Ok(()) };
        // The bus answers for who is gone. Nobody else answers for another.
        if !is_from_bus(message) && header.sender().is_none_or(|sender| sender.as_str() != whose) {
            return Ok(());
        }
        self.calls.remove(&serial);
        let is_error = message.message_type() == Type::Error;
        match call {
            Call::Follow if is_error => return Err("the bus does not say who holds which name".into()),
            Call::Follow => {}
            Call::OwnerOf(name) => {
                let owner = if is_error { None } else { Some(message.body().deserialize::<String>()?) };
                self.has_name(name, owner, now)?;
            }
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
        // Whatever it was asked before that needs no answer any more.
        let known = self.files.asked.iter().take_while(|(asked, _)| *asked != serial).count().saturating_add(1);
        let later = self.files.asked.split_off(known.min(self.files.asked.len()));
        for (older, _) in std::mem::replace(&mut self.files.asked, later) {
            self.calls.remove(&older);
        }
        self.files.answered = Some(now);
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
                    self.files.ending = Some(now);
                    for open in self.requests.values_mut().filter(|open| matches!(open.stage, Stage::Waiting)) {
                        open.old_files.clone_from(&self.files.owner);
                    }
                }
                Vec::new()
            }
            Err(_) => return self.end_waiting("Files shows no dialogs for other apps", now),
        };
        let listed: HashMap<String, u32> = listed.into_iter().take(MAX_REQUESTS.saturating_mul(2)).collect();
        let mut lost = Vec::new();
        for (id, open) in &mut self.requests {
            let Stage::Asked(asked) = &mut open.stage else { continue };
            match listed.get(&name(self.run, *id)).map(|number| At::read(*number)) {
                Some(at) => {
                    if at == At::HandingOver && asked.at != at {
                        (asked.until, asked.is_last) = (after(now, UNTIL_HANDED_OVER), false);
                    }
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
        let Some(owner) = &self.files.owner else { return Ok(()) };
        for other in listed.into_keys() {
            if !self.requests.iter().any(|(id, open)| matches!(open.stage, Stage::Asked(_)) && name(self.run, *id) == other) {
                self.out.push(to_files(owner, "Close", true, &other)?);
            }
        }
        Ok(())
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
                    // It may have lost its name by now, to the next one.
                    open.old_files = header.sender().map(|sender| sender.as_str().into());
                    if self.files.owner == open.old_files {
                        self.files.ending = Some(now);
                    }
                }
                return Ok(());
            }
            let reason = match error.rsplit('.').next() {
                Some("NotSupported") => "Files does not show this kind of dialog",
                Some("NoReply") => "Files ended",
                _ => "Files could not show the dialog, or hand over the choice",
            };
            return self.drop_with(id, reason, now);
        }
        let Ok((outcome, answer)) = message.body().deserialize::<(String, Answer)>() else {
            return self.drop_with(id, "Files' answer is not as agreed", now);
        };
        match outcome.as_str() {
            "chosen" => {}
            "canceled" => return self.finish(id, CANCELED, HashMap::new()),
            _ => return self.drop_with(id, "Files' answer is not as agreed", now),
        }
        open.filter = answer.filter;
        let choice = match Choice::read(answer, open.request.kind, open.request.allows_several) {
            Ok(choice) => choice,
            Err(reason) => return self.drop_with(id, reason, now),
        };
        open.stage = Stage::Looking { choice: Some(choice), end: after(now, LOOK) };
        Ok(())
    }

    fn looked(&mut self, id: u64, found: Result<Found, &'static str>) -> zbus::Result<()> {
        self.looks.remove(&id);
        // A request that ended meanwhile has nobody to tell.
        let Some(open) = self.requests.get(&id) else { return Ok(()) };
        match found {
            Ok(Found { uris, is_writable }) => {
                let results = open.request.results(uris, is_writable && open.only_shows == Some(false), open.filter);
                self.finish(id, DONE, results)
            }
            Err(reason) => self.drop_with(id, reason, Instant::now()),
        }
    }

    // ---- Who holds which name.

    fn owner_changed(&mut self, message: &Message, now: Instant) -> zbus::Result<()> {
        let body = message.body();
        let Ok((name, _, owner)) = body.deserialize::<(&str, &str, &str)>() else { return Ok(()) };
        match [FRONT_END, FILES].into_iter().find(|known| *known == name) {
            Some(name) => self.has_name(name, (!owner.is_empty()).then(|| owner.into()), now),
            None => Ok(()),
        }
    }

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
        self.calls.retain(|_, (call, _)| *call != Call::Alive);
        let Some(gone) = gone.owner else { return Ok(()) };
        let mut failed = Vec::new();
        for (id, open) in &mut self.requests {
            match &mut open.stage {
                // It goes to the next one, but not for ever: not to one that ends at each start.
                Stage::Waiting if open.old_files.take().as_ref() != Some(&gone) => failed.push(*id),
                // The bus answers for it as it goes. One that only gave its name away has a moment.
                Stage::Asked(asked) => {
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
            match look_at(id, choice, look.progress.clone(), self.tell.clone()) {
                Ok(()) => drop(self.looks.insert(id, look)),
                Err(_) => self.drop_with(id, "there is no thread for the look", now)?,
            }
        }
        Ok(())
    }

    /// Starts Files, asks it, and hands it the requests that wait.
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
            waiting.sort_unstable();
            for id in waiting {
                let Some(open) = self.requests.get_mut(&id) else { continue };
                let (kind, details) = open.request.for_files();
                let message = to_files(&owner, "Choose", false, &(name(self.run, id), kind, details))?;
                let until = after(open.started, UNTIL_SHOWN);
                open.stage = Stage::Asked(Asked { owner: owner.clone(), listed: now, at: At::Preparing, until, is_last: false });
                self.calls.insert(message.primary_header().serial_num().get(), (Call::Choose(id), owner.clone()));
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
        self.calls.insert(serial, (Call::Alive, owner));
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
            match &open.stage {
                Stage::Waiting => next.push(self.waits_until(open, now)),
                Stage::Asked(asked) => {
                    next.extend((asked.at != At::Person).then_some(asked.until));
                    if self.files.asked.is_empty() {
                        next.push(after(self.files.answered.unwrap_or(now), BETWEEN_QUESTIONS));
                    }
                }
                Stage::Looking { end, .. } => next.push(after(now, BETWEEN_LOOKS).min(*end)),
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
        self.log(reason, now);
        self.end(id, ENDED)
    }

    /// It failed, and Files has ended it already.
    fn drop_with(&mut self, id: u64, reason: &'static str, now: Instant) -> zbus::Result<()> {
        self.log(reason, now);
        self.finish(id, ENDED, HashMap::new())
    }

    fn end_waiting(&mut self, reason: &'static str, now: Instant) -> zbus::Result<()> {
        let ids: Vec<u64> = self.requests.iter().filter(|(_, open)| !matches!(open.stage, Stage::Looking { .. })).map(|(id, _)| *id).collect();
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
        self.calls.retain(|_, (call, _)| *call != Call::Choose(id));
        self.out.push(open.answer.build(&(response, results))?);
        Ok(())
    }

    // ---- Words.

    /// A request that is never begun.
    fn turn_away(&mut self, call: &Message, reason: &'static str, now: Instant) -> zbus::Result<()> {
        self.log(reason, now);
        self.out.push(answer(call, &(ENDED, HashMap::<&str, Value<'_>>::new()))?);
        Ok(())
    }

    fn refuse(&mut self, call: &Message, error: &'static str, words: &'static str) -> zbus::Result<()> {
        self.out.push(Message::error(&call.header(), error)?.build(&words)?);
        Ok(())
    }

    /// For the journal: why an app got nothing. An app can bring some of it about as often as it
    /// likes, so each reason is said once in a while.
    fn log(&mut self, reason: &'static str, now: Instant) {
        if self.said.get(reason).is_none_or(|said| after(*said, SAID_ONCE_IN) <= now) {
            self.said.insert(reason, now);
            say(format_args!("a file dialog ended with an error: {reason}"));
        }
    }

    fn ask_bus(&mut self, call: Call, member: &'static str, body: &(impl serde::Serialize + DynamicType)) -> zbus::Result<()> {
        let message = Message::method_call("/org/freedesktop/DBus", member)?.destination(BUS)?.interface(BUS)?.build(body)?;
        self.calls.insert(message.primary_header().serial_num().get(), (call, BUS.into()));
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

fn look_at(id: u64, choice: Choice, progress: Arc<Progress>, tell: mpsc::Sender<Event>) -> std::io::Result<()> {
    thread("look").spawn(move || {
        let found = choice.look(&progress);
        let _ = tell.blocking_send(Event::Looked(id, found));
    })?;
    Ok(())
}

/// Later than any time that is waited for here, it is that time itself.
fn after(start: Instant, time: Duration) -> Instant {
    start.checked_add(time).unwrap_or(start)
}

/// How often each app has asked. All apps without an id are one.
#[derive(Debug, Default)]
struct Apps(HashMap<String, Instant>);

impl Apps {
    /// Each request moves an app's time on by one step. It may be some steps ahead, and no more.
    fn may_ask(&mut self, app: &str, now: Instant) -> bool {
        self.0.retain(|_, time| *time > now);
        let time = self.0.get(app).copied().unwrap_or(now);
        let most = after(now, ONE_IN.saturating_mul(AT_A_STROKE.saturating_sub(1)));
        // Only a program outside a sandbox can make up ids, and then it holds up nobody for long.
        if time > most || self.0.len() >= MAX_REQUESTS.saturating_mul(4) {
            return false;
        }
        self.0.insert(app.into(), after(time, ONE_IN));
        true
    }
}
