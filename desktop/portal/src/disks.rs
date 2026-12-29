//! Files on external disks that apps were given: held while the apps run, so that the volume does not
//! close for a rest (T2325), and let go of when the disk is to be taken out (T2034).
//!
//! The hold is one handle on a volume (`disks/holds.rs`). Which apps were given a file of it is asked
//! of the document portal at each change of the disks' file, `soon` included, so nothing has to be
//! remembered across a start of this program. What our own file dialog gives is held at once. Which
//! apps run is in `disks/running.rs`.
//!
//! The service closes a volume for a rest only when it is told that it may (`MayRest`). That is said
//! for a `soon` after the document portal has answered anew, while nothing is held on the volume, and
//! once more when the last hold on it ends. When anything cannot be told, nothing is said, and the
//! volume stays open.
//!
//! The document portal shows an app its files through a file system of its own, and keeps what an app
//! has looked at after the app has let go of it. That holds the disk: an eject would end `busy`, with
//! nobody to name. It lets go of a file when an app's grant for it is given again. So at `closing`,
//! each grant for a file of that volume is given again as it is.
//!
//! No grant is changed: the call adds rights to those that are there, and here it adds none. So an
//! eject that is refused has cost no app its file, and one that was withdrawn meanwhile stays so. An
//! app that has a file open keeps the disk busy all the same.
//!
//! What is closing is in the file of `rouge-disks` (os/services/disks/com.rougeos.Disks.varlink).
pub mod hand_over;
mod holds;
mod running;

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fmt::Write as _;
use std::future::{Future, pending, poll_fn};
use std::io;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::task::Poll;
use std::thread::sleep;
use std::time::Duration;

use rouge_portal::app::is_app_id;
use serde_json::{Value as Json, json};
use tokio::net::UnixStream;
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;
use zbus::Connection;
use zbus::proxy::{Builder, CacheProperties, MethodFlags};

use crate::say;
use crate::store::{Log, Watch, read};

use holds::{Holds, Volume};
pub use hand_over::{hold_chosen, listen};
use running::{is_unit_of, unit_events};
pub use running::Places;
use running::{Wakes, running};

const FILE: &str = "state.json";
/// For the log.
const ABOUT: &str = "the file of the external disks";
const FOLDER: &str = "the folder of the external disks' file";
/// More than its 32 disks with 32 volumes each.
const MAX: u64 = 1024 * 1024;
/// The shortest time between two reads. The service waits about a second for those who hold a volume.
const PAUSE: Duration = Duration::from_millis(50);
/// How often to try again when nothing can be watched.
const RETRY: Duration = Duration::from_secs(30);
/// How long the portal may take for all files of a disk. Past it, the service has given up.
const LIMIT: Duration = Duration::from_secs(5);
/// How long the portal may take to say what the apps were given. The service gives a rest up after
/// about a second, and an eject that comes meanwhile is not to be kept waiting.
const LOOK: Duration = Duration::from_secs(1);
/// Where the disk service is asked.
pub const SOCKET: &str = "/run/rouge-disks/disks";
/// Where Kit asks for a hold, under the runtime folder.
pub const HOLD_SOCKET: &str = "rouge-portal/hold";
/// How long a file on its way is held for once nothing of the start is under way any more.
pub const ON_THE_WAY: Duration = Duration::from_secs(60);
/// How long a caller that stays connected and says nothing is waited for.
pub const CONNECTED: Duration = Duration::from_secs(600);
const MOST_SEEN: usize = 64;

/// What the task that holds hears of.
pub enum Event {
    File(Snapshot),
    /// These are about to be handed to an app: what holds them is named by a ticket, a new one or
    /// `ticket`. No `app`: it is only asked what is closed, and nothing is held. `opened`: a volume, with
    /// its folder, that was opened again just before.
    Hold { ticket: Option<u64>, app: Option<String>, uris: Vec<String>, opened: Option<(String, String)>, answer: oneshot::Sender<Held> },
    /// What the ticket holds went out to the app, which these units were asked to start.
    Handed(u64, Vec<String>),
    /// What the ticket holds did not go.
    Left(u64),
    /// An app that something is held for may have ended.
    Ran,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    written: u64,
    volumes: Vec<Volume>,
    /// The folders of an eject that was not acted on yet.
    closing: Vec<String>,
}

/// The folder in which `rouge-disks` keeps this person's file.
pub fn folder() -> PathBuf {
    Path::new("/run/rouge/disks").join(rustix::process::getuid().as_raw().to_string())
}

/// The first watch, made before the program answers anybody, so that it misses nothing after that.
/// None on a computer without that service: there is nothing to follow.
pub fn watch(folder: &Path) -> Option<io::Result<Watch>> {
    folder.parent().is_some_and(Path::is_dir).then(|| Watch::new(folder, &[FILE]))
}

/// Sends what the file says of open and closing volumes, at each change of that, for ever: on a way of
/// its own, which the keeper takes before anything else.
pub fn follow(folder: &Path, mut watched: io::Result<Watch>, tell: &mpsc::UnboundedSender<Snapshot>) {
    let (mut file_log, mut folder_log) = (Log::default(), Log::default());
    let (mut last, mut told) = (0, None);
    loop {
        // Watched first and read second: a change between the two is an event already waiting.
        // No file, or one that is not understood, says of nothing that it is closing.
        let text = read(&folder.join(FILE), MAX);
        file_log.say(ABOUT, text.as_ref().err().cloned().unwrap_or_default());
        // A file that is not there or not understood says nothing: what is held stays.
        if let Some(now) = text.ok().flatten().and_then(|text| snapshot(&text, &mut last))
            && (!now.closing.is_empty() || told.as_ref() != Some(&now.volumes))
        {
            told = Some(now.volumes.clone());
            if tell.send(now).is_err() {
                return;
            }
        }
        match watched.and_then(|watch| watch.wait()) {
            Ok(()) => {
                folder_log.say(FOLDER, String::new());
                sleep(PAUSE);
            }
            Err(error) => {
                folder_log.say(FOLDER, format!("it cannot be watched, so it is read every {} s: {error}", RETRY.as_secs()));
                sleep(RETRY);
            }
        }
        watched = Watch::new(folder, &[FILE]);
    }
}

/// The file's open and closing volumes. `closing`: the folders of what is closing by an eject after
/// `last`, which becomes the last of them. The numbers only go up, also when the service starts again.
/// None: it is not understood.
fn snapshot(text: &[u8], last: &mut u64) -> Option<Snapshot> {
    let state: Json = serde_json::from_slice(text).unwrap_or_default();
    let list = |of: &Json, key: &str| of.get(key).and_then(Json::as_array).cloned().unwrap_or_default();
    let number = |of: &Json, key: &str| of.get(key).and_then(Json::as_u64);
    let word = |of: &Json, key: &str| of.get(key).and_then(Json::as_str).map(str::to_owned);
    if number(&state, "version") != Some(1) {
        return None;
    }
    let mut now = Snapshot { written: number(&state, "written").unwrap_or_default(), ..Snapshot::default() };
    let before = *last;
    for disk in list(&state, "disks") {
        let eject = disk.get("closing").and_then(|closing| number(closing, "eject"));
        let is_new = eject.is_some_and(|eject| eject > before);
        *last = eject.unwrap_or_default().max(*last);
        for volume in list(&disk, "volumes") {
            let state = word(&volume, "state");
            if !matches!(state.as_deref(), Some("open" | "closing")) {
                continue;
            }
            // (An empty folder would be every file there is.)
            let (Some(id), Some(folder)) = (word(&volume, "volume"), word(&volume, "folder").filter(|folder| folder.len() > 1)) else { continue };
            if is_new && state.as_deref() == Some("closing") {
                now.closing.push(folder.clone());
            }
            let is_soon = word(&volume, "rest").as_deref() == Some("soon");
            now.volumes.push(Volume { id, folder, is_closing: eject.is_some(), is_soon });
        }
    }
    Some(now)
}

/// Whether the portal's path, which ends with a NUL, is of a file in one of the folders. Not the
/// folder itself: no dialog gives an app a whole volume (T2034). One that ever does has to be let go
/// of too, and this is the line that decides it.
fn is_inside(path: &[u8], folders: &[String]) -> bool {
    folders.iter().any(|folder| path.strip_prefix(folder.as_bytes()).is_some_and(|rest| rest.starts_with(b"/")))
}

/// Whether an app that was given the path was given something of the volume in `folder`.
fn is_of(path: &[u8], folder: &str) -> bool {
    let path = path.strip_suffix(b"\0").unwrap_or(path);
    path.strip_prefix(folder.as_bytes()).is_some_and(|rest| rest.is_empty() || rest.starts_with(b"/"))
}

/// The `file://` URI of a path, as our dialog makes it.
fn uri_of(path: &[u8]) -> String {
    let mut uri = String::from("file://");
    for &byte in path {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => uri.push(char::from(byte)),
            _ => {
                let _ = write!(uri, "%{byte:02X}");
            }
        }
    }
    uri
}

/// The path of a `file://` URI, as our dialog makes it.
fn path_of(uri: &str) -> Vec<u8> {
    let mut bytes = uri.strip_prefix("file://").unwrap_or_default().bytes();
    let mut path = Vec::new();
    while let Some(byte) = bytes.next() {
        let digit = |byte: Option<u8>| byte.and_then(|byte| char::from(byte).to_digit(16)).and_then(|digit| u8::try_from(digit).ok());
        path.push(match byte {
            b'%' => digit(bytes.next()).zip(digit(bytes.next())).map_or(b'%', |(high, low)| high << 4 | low),
            byte => byte,
        });
    }
    path
}

/// What is held, and what is needed to say for whom.
pub struct Keeper {
    holds: Holds,
    wakes: Wakes,
    places: Places,
    /// Where the desktop reads for whom (`Holds::report`).
    report: Option<PathBuf>,
    snapshot: Snapshot,
    reported: String,
    /// What is held for files on their way, by ticket.
    pending: BTreeMap<u64, Pending>,
    ticket: u64,
    /// The folders that volumes have had, each with its volume, the oldest first: what tells a closed one.
    seen: VecDeque<(String, String)>,
    /// The volumes that were opened again and that the file does not name yet, by folder, and until when
    /// that is waited for.
    ahead: BTreeMap<String, (Volume, Instant)>,
    /// How long a hold waits to see its app, once nothing of the start is under way.
    limit: Duration,
    /// When it is looked again, where something will not be told; and whether the documents are to be
    /// asked then.
    again: Option<Instant>,
    is_owed: bool,
    /// The folders of each eject, for the task that has the document portal let go of them.
    renew: mpsc::UnboundedSender<Vec<String>>,
    renewals: Option<mpsc::UnboundedReceiver<Vec<String>>>,
}

/// Files on their way to an app.
struct Pending {
    /// Empty: no app's name, which is never seen running and never told.
    app: String,
    /// None while the caller is still connected, and has not said that they went: no time runs.
    units: Option<Vec<String>>,
    until: Option<Instant>,
    /// How many addresses it is of: no more units than that are looked for.
    most: usize,
}

/// What the keeper says of a `Hold`.
pub struct Held {
    pub ticket: u64,
    /// One for each address: `held`, `closed` or `other`.
    pub words: Vec<&'static str>,
    /// The volumes of the closed ones: each one's id, and the folder it had.
    pub closed: Vec<(String, String)>,
}

impl Keeper {
    pub fn new(places: Places, report: Option<PathBuf>, tell: mpsc::Sender<Event>) -> Self {
        let (renew, renewals) = mpsc::unbounded_channel();
        Self {
            renew,
            renewals: Some(renewals),
            holds: Holds::default(),
            wakes: Wakes::new(tell),
            places,
            report,
            snapshot: Snapshot::default(),
            reported: String::new(),
            pending: BTreeMap::new(),
            ticket: 0,
            seen: VecDeque::new(),
            ahead: BTreeMap::new(),
            limit: ON_THE_WAY,
            again: None,
            is_owed: false,
        }
    }

    /// The volume that is open and has `path`, and else the folder that a closed one had.
    fn volume_of(&self, path: &[u8]) -> Result<&Volume, Option<&(String, String)>> {
        match self.snapshot.volumes.iter().find(|volume| is_of(path, &volume.folder)) {
            Some(volume) => Ok(volume),
            None => Err(self.seen.iter().find(|(folder, _)| is_of(path, folder))),
        }
    }

    /// The last of the file's volumes, with what was opened again and is not in it yet.
    fn follow(&mut self, mut snapshot: Snapshot) {
        let now = Instant::now();
        self.ahead.retain(|folder, (_, until)| *until > now && !snapshot.volumes.iter().any(|volume| volume.folder == *folder));
        for (volume, _) in self.ahead.values() {
            let is_closing = snapshot.volumes.iter().any(|other| other.id == volume.id && other.is_closing);
            snapshot.volumes.push(Volume { is_closing, ..volume.clone() });
        }
        self.snapshot = snapshot;
        // First: an eject waits for this.
        self.holds.follow(&self.snapshot.volumes);
        if !self.snapshot.closing.is_empty() {
            // Nobody takes them any more only when the program ends.
            let _ = self.renew.send(std::mem::take(&mut self.snapshot.closing));
        }
        for volume in &self.snapshot.volumes {
            if !self.seen.iter().any(|(folder, _)| *folder == volume.folder) {
                self.seen.push_back((volume.folder.clone(), volume.id.clone()));
            }
        }
        while self.seen.len() > MOST_SEEN {
            let is_open = |folder: &String| self.snapshot.volumes.iter().any(|volume| volume.folder == *folder);
            let Some(oldest) = self.seen.iter().position(|(folder, _)| !is_open(folder)) else { break };
            self.seen.remove(oldest);
        }
    }

    fn opened(&mut self, id: String, folder: String) {
        if self.snapshot.volumes.iter().any(|volume| volume.folder == folder) {
            return;
        }
        // (A volume that the file says is closing is closing, however it was opened.)
        let is_closing = self.snapshot.volumes.iter().any(|volume| volume.id == id && volume.is_closing);
        let until = self.after(self.limit);
        let volume = Volume { id, folder: folder.clone(), is_closing, is_soon: false };
        self.ahead.insert(folder, (volume.clone(), until));
        self.snapshot.volumes.push(volume);
    }

    fn hold(&mut self, ticket: Option<u64>, app: Option<String>, uris: &[String], opened: Option<(String, String)>) -> Held {
        if let Some((id, folder)) = opened {
            self.opened(id, folder);
        }
        let ticket = ticket.unwrap_or_else(|| {
            self.ticket = self.ticket.wrapping_add(1);
            self.ticket
        });
        let is_asked_only = app.is_none();
        let app = app.filter(|app| is_app_id(app)).unwrap_or_default();
        let (mut words, mut closed) = (Vec::new(), BTreeMap::new());
        for uri in uris {
            let found = self.volume_of(&path_of(uri)).cloned().map_err(Option::<&(String, String)>::cloned);
            words.push(match found {
                Ok(volume) if is_asked_only && self.holds.is_there(&volume.folder) => "other",
                Ok(volume) if !is_asked_only && self.holds.add_on_the_way(&volume, ticket, &app) => "held",
                Ok(volume) => {
                    closed.insert(volume.folder, volume.id);
                    "closed"
                }
                Err(Some((folder, id))) => {
                    closed.insert(folder, id);
                    "closed"
                }
                Err(None) => "other",
            });
        }
        if words.contains(&"held") {
            let pending = self.pending.entry(ticket).or_insert(Pending { app, units: None, until: None, most: 0 });
            pending.most = pending.most.saturating_add(uris.len());
        }
        Held { ticket, words, closed: closed.into_iter().map(|(folder, id)| (id, folder)).collect() }
    }

    /// `limit` from now, with a wake then.
    fn after(&self, limit: Duration) -> Instant {
        let now = Instant::now();
        let until = now.checked_add(limit).unwrap_or(now);
        self.wakes.at(until);
        until
    }

    /// Something will not be told: it is looked at again after a while.
    fn look_again(&mut self) {
        if self.again.is_none_or(|at| at <= Instant::now()) {
            self.again = Some(self.after(self.limit));
        }
    }

    /// Moves on what is held for files on their way. Returns the folders that are held for nobody any
    /// more, and whether there is something new to read.
    fn pass(&mut self, apps: &BTreeMap<String, running::Signs>) -> (Vec<String>, bool) {
        let now = Instant::now();
        let (mut over, mut is_new, mut wake) = (Vec::new(), false, Vec::new());
        for (&ticket, pending) in &mut self.pending {
            // While its caller is connected, nothing runs out.
            let Some(units) = &pending.units else { continue };
            // An app that runs has a hold of its own from then; this one goes on for the start.
            if apps.contains_key(&pending.app) {
                self.holds.arrived(ticket);
            }
            let events: Vec<_> = units.iter().filter_map(|unit| unit_events(&self.places, unit)).collect();
            if !events.is_empty() {
                is_new |= self.wakes.watch(&running::Signs::of(events));
                pending.until = None;
                continue;
            }
            match pending.until {
                None => {
                    let until = now.checked_add(self.limit).unwrap_or(now);
                    pending.until = Some(until);
                    wake.push(until);
                    // With no time at all, at once.
                    is_new |= until <= now;
                }
                Some(until) if until <= now => over.push(ticket),
                Some(_) => {}
            }
        }
        for until in wake {
            self.wakes.at(until);
        }
        let mut released = Vec::new();
        for ticket in over {
            released.extend(self.let_go(ticket));
        }
        (released, is_new)
    }

    fn let_go(&mut self, ticket: u64) -> Vec<String> {
        self.pending.remove(&ticket);
        self.holds.forget(ticket)
    }

    /// `documents`: the paths that an app was given, as the document portal has them. Returns the
    /// volumes that may rest, each with the number of the file that was read. What the file says next
    /// comes on `news`, and is not kept waiting by the document portal.
    pub async fn take<F, Asked>(&mut self, event: Event, news: &mut mpsc::UnboundedReceiver<Snapshot>, documents: F) -> Vec<(String, u64)>
    where
        F: Fn(String) -> Asked,
        Asked: Future<Output = zbus::Result<Vec<Vec<u8>>>>,
    {
        let mut is_file = matches!(event, Event::File(_));
        let mut left = Vec::new();
        match event {
            Event::File(snapshot) => self.follow(snapshot),
            Event::Hold { ticket, app, uris, opened, answer } => {
                let held = self.hold(ticket, app, &uris, opened);
                // Nobody waits for it any more: nothing was handed over.
                let ticket = held.ticket;
                if answer.send(held).is_err() {
                    left = self.let_go(ticket);
                }
            }
            Event::Handed(ticket, mut units) => {
                if let Some(pending) = self.pending.get_mut(&ticket) {
                    units.retain(|unit| is_unit_of(unit, &pending.app));
                    units.truncate(pending.most);
                    pending.units = Some(units);
                    // From now on, what is under way says how long.
                    pending.until = None;
                }
            }
            Event::Left(ticket) => left = self.let_go(ticket),
            Event::Ran => {}
        }
        let mut released = left;
        released.extend(self.settle());
        let is_owed = std::mem::take(&mut self.is_owed);
        if !is_file && !is_owed && released.is_empty() {
            return Vec::new();
        }
        let is_answered = loop {
            let came = {
                let mut asked = pin!(tokio::time::timeout(LOOK, self.look(&documents)));
                poll_fn(|context| match news.poll_recv(context) {
                    Poll::Ready(Some(snapshot)) => Poll::Ready(Err(snapshot)),
                    _ => asked.as_mut().poll(context).map(Ok),
                })
                .await
            };
            match came {
                Ok(Ok(Ok(()))) => break true,
                // (No names of files or apps in the log.)
                Ok(Ok(Err(error))) => {
                    say(format_args!("a drive stays open: the document portal says: {}", kind_of(&error)));
                    break false;
                }
                Ok(Err(_)) => {
                    say("a drive stays open: the document portal does not answer");
                    break false;
                }
                // The look is broken off: what is closing is let go of first, and it starts over.
                Err(snapshot) => {
                    self.follow(snapshot);
                    released.extend(self.settle());
                    is_file = true;
                }
            }
        };
        released.extend(self.settle());
        if !is_answered {
            return Vec::new();
        }
        let may_rest = |volume: &&Volume| {
            let is_asked_for = is_file && volume.is_soon || released.contains(&volume.folder);
            is_asked_for && !volume.is_closing && !self.holds.is_held(volume)
        };
        self.snapshot.volumes.iter().filter(may_rest).map(|volume| (volume.id.clone(), self.snapshot.written)).collect()
    }

    /// Holds for each app that runs and was given something of an open volume. An error: it is not
    /// known whether all was found.
    async fn look<F, Asked>(&mut self, documents: F) -> zbus::Result<()>
    where
        F: Fn(String) -> Asked,
        Asked: Future<Output = zbus::Result<Vec<Vec<u8>>>>,
    {
        let open: Vec<&Volume> = self.snapshot.volumes.iter().filter(|volume| !volume.is_closing).collect();
        if open.is_empty() {
            return Ok(());
        }
        let apps = running(&self.places).ok_or_else(|| zbus::Error::Failure("which apps run cannot be read".into()))?;
        let mut ended = Ok(());
        for app in apps.into_keys() {
            if open.iter().all(|volume| self.holds.is_for(volume, &app)) {
                continue;
            }
            match documents(app.clone()).await {
                Ok(paths) => {
                    for volume in &open {
                        if paths.iter().any(|path| is_of(path, &volume.folder)) {
                            self.holds.add(volume, &app);
                        }
                    }
                }
                // The others are asked all the same.
                Err(error) => ended = Err(error),
            }
        }
        ended
    }

    /// Lets go of what has ended, watches the rest, and says for whom it holds. Returns the folders
    /// that are held for nobody any more because their apps have ended.
    fn settle(&mut self) -> Vec<String> {
        let mut released = Vec::new();
        let now = Instant::now();
        if self.ahead.values().any(|(_, until)| *until <= now) {
            let expired: Vec<String> = self.ahead.iter().filter(|(_, (_, until))| *until <= now).map(|(folder, _)| folder.clone()).collect();
            expired.iter().for_each(|folder| drop(self.ahead.remove(folder)));
            self.snapshot.volumes.retain(|volume| !expired.contains(&volume.folder));
            self.holds.follow(&self.snapshot.volumes);
        }
        loop {
            // Where it cannot be read which apps run, everything stays held.
            let Some(apps) = running(&self.places) else {
                self.is_owed = true;
                self.look_again();
                break;
            };
            let (over, mut is_new) = self.pass(&apps);
            released.extend(over);
            released.extend(self.holds.keep(|app| apps.contains_key(app)));
            for app in self.holds.apps() {
                if let Some(signs) = apps.get(app) {
                    is_new |= self.wakes.watch(signs);
                }
            }
            if !is_new {
                break;
            }
        }
        if self.wakes.has_failed() {
            self.look_again();
        }
        let report = self.holds.report(self.snapshot.written);
        if let Some(file) = self.report.as_ref().filter(|_| report != self.reported) {
            match rouge_portal::files::replace(file, &report) {
                Ok(()) => self.reported = report,
                Err(error) => say(format_args!("the desktop cannot be told for whom a drive is held: {error}")),
            }
        }
        released
    }
}

/// Tells the service that the volume may rest: its `soon` in the file number `written` has been looked
/// at, and nothing is held. What it answers changes nothing here, and a service that does not know the
/// call closes nothing by it.
async fn may_rest(socket: &Path, volume: &str, written: u64) -> io::Result<()> {
    let stream = UnixStream::connect(socket).await?;
    let call = json!({ "method": "com.rougeos.Disks.MayRest", "parameters": { "volume": volume, "written": written } });
    let mut message = call.to_string().into_bytes();
    message.push(0);
    let mut left = message.as_slice();
    while !left.is_empty() {
        stream.writable().await?;
        match stream.try_write(left) {
            Ok(sent) => left = left.get(sent..).unwrap_or_default(),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(error),
        }
    }
    // The connection stays until the answer has begun, so that the call is taken.
    loop {
        stream.readable().await?;
        match stream.try_read(&mut [0; 64]) {
            Ok(_) => return Ok(()),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(error),
        }
    }
}

/// Holds, and at an eject has the portal let go. It never ends.
pub async fn run(bus: Connection, mut keeper: Keeper, mut events: mpsc::Receiver<Event>, mut news: mpsc::UnboundedReceiver<Snapshot>) -> String {
    if let Some(renewals) = keeper.renewals.take() {
        tokio::spawn(let_the_portal_go(bus.clone(), renewals));
    }
    loop {
        // What the file says goes before all else: an eject waits for it.
        let event = poll_fn(|context| match news.poll_recv(context) {
            Poll::Ready(Some(snapshot)) => Poll::Ready(Some(Event::File(snapshot))),
            _ => events.poll_recv(context),
        })
        .await;
        let Some(event) = event else { break };
        for (volume, written) in keeper.take(event, &mut news, |app| given(&bus, app)).await {
            // Not waited for: an eject comes next.
            tokio::spawn(async move {
                if let Ok(Err(error)) = tokio::time::timeout(LOOK, may_rest(Path::new(SOCKET), &volume, written)).await {
                    say(format_args!("a drive stays open: the disk service cannot be told: {error}"));
                }
            });
        }
    }
    pending().await
}

/// Has the document portal let go of the files of each eject, one eject after the other, beside the
/// keeper: it goes on meanwhile.
async fn let_the_portal_go(bus: Connection, mut ejects: mpsc::UnboundedReceiver<Vec<String>>) {
    while let Some(folders) = ejects.recv().await {
        match tokio::time::timeout(LIMIT, renew(&bus, &folders)).await {
            Ok(Ok(())) => {}
            // (No names of files or apps in the log.)
            Ok(Err(error)) => say(format_args!("the document portal may still hold a disk: {}", kind_of(&error))),
            Err(_) => say("the document portal may still hold a disk: it does not answer"),
        }
    }
}

/// What kind of error it is, without its text, which can name a file or an app.
fn kind_of(error: &zbus::Error) -> &str {
    match error {
        zbus::Error::MethodError(name, ..) => name.as_str(),
        zbus::Error::InputOutput(_) => "an input or output error",
        _ => "an error",
    }
}

async fn documents_portal(bus: &Connection) -> zbus::Result<zbus::Proxy<'static>> {
    Builder::new(bus)
        .destination("org.freedesktop.portal.Documents")?
        .path("/org/freedesktop/portal/documents")?
        .interface("org.freedesktop.portal.Documents")?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

/// The paths that the documents of `app` are at, or of every document for an empty one.
async fn list(portal: &zbus::Proxy<'_>, app: &str) -> zbus::Result<HashMap<String, Vec<u8>>> {
    // A portal that does not run holds nothing, and is not started for this.
    match portal.call_with_flags("List", MethodFlags::NoAutoStart.into(), &app).await {
        Err(zbus::Error::MethodError(name, ..)) if name.as_str().ends_with(".ServiceUnknown") || name.as_str().ends_with(".NameHasNoOwner") => Ok(HashMap::new()),
        files => Ok(files?.unwrap_or_default()),
    }
}

async fn given(bus: &Connection, app: String) -> zbus::Result<Vec<Vec<u8>>> {
    Ok(list(&documents_portal(bus).await?, &app).await?.into_values().collect())
}

async fn renew(bus: &Connection, folders: &[String]) -> zbus::Result<()> {
    let portal = documents_portal(bus).await?;
    let flags = MethodFlags::NoAutoStart.into();
    // One that fails, because it is gone meanwhile, keeps no other waiting. The last is told of.
    let mut ended = Ok(());
    for (file, _) in list(&portal, "").await?.into_iter().filter(|(_, path)| is_inside(path, folders)) {
        let apps: HashMap<String, Vec<String>> = match portal.call_with_flags("Info", flags, &file).await {
            Ok(answer) => answer.map(|(_, apps): (Vec<u8>, _)| apps).unwrap_or_default(),
            Err(error) => {
                ended = Err(error);
                continue;
            }
        };
        for app in apps.keys() {
            let no_more: &[&str] = &[];
            if let Err(error) = portal.call_with_flags::<_, _, ()>("GrantPermissions", flags, &(&file, app, no_more)).await {
                ended = Err(error);
            }
        }
    }
    ended
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::{BufRead, BufReader, Write};
    use rustix::process::{WaitId, WaitIdOptions, waitid};
    use std::sync::Mutex;

    /// The interface's own examples: what each says is closing.
    #[test]
    fn the_examples_of_the_interface() {
        let examples = include_str!("../../../os/services/disks/examples.jsonl");
        let mut seen: Vec<(String, Vec<String>)> = Vec::new();
        for line in examples.lines() {
            let example: Json = serde_json::from_str(line).expect("an example");
            let Some(state) = example.get("state") else { continue };
            let folders = snapshot(state.to_string().as_bytes(), &mut 0).expect("understood").closing;
            if !folders.is_empty() {
                seen.push((example["name"].as_str().expect("a name").to_owned(), folders));
            }
        }
        let first = "/run/media/ann/3f9a1c2b-41-p1-417";
        let one = |name: &str, folder: &str| (name.to_owned(), vec![folder.to_owned()]);
        // The base's newer examples of a closing, once its file has them.
        for newer in ["state-closing-asking", "state-closing-writing", "state-shared-closing"] {
            let is_there = examples.contains(&format!("\"{newer}\""));
            assert_eq!(seen.contains(&one(newer, first)), is_there, "{newer}");
            seen.retain(|(name, _)| name != newer);
        }
        assert_eq!(
            seen,
            [
                one("state-closing", first),
                one("state-closing-sign-out", first),
                one("state-closing-shutdown", first),
                one("state-closing-one-closed", "/run/media/ann/3f9a1c2b-41-p2-420"),
            ]
        );
    }

    fn closing(ejects: &[u64]) -> Vec<u8> {
        let disk = |eject: &u64| format!(r#"{{"closing":{{"eject":{eject}}},"volumes":[{{"volume":"c","state":"closing","folder":"/d{eject}"}},{{"volume":"o","state":"open","folder":"/o"}}]}}"#);
        format!(r#"{{"version":1,"disks":[{}]}}"#, ejects.iter().map(disk).collect::<Vec<_>>().join(",")).into_bytes()
    }

    #[test]
    fn each_eject_once() {
        let mut last = 0;
        let mut read = |ejects| snapshot(&closing(ejects), &mut last).expect("understood").closing;
        assert_eq!(read(&[7]), ["/d7"]);
        assert!(read(&[7]).is_empty());
        assert_eq!(read(&[9, 7, 8]), ["/d9", "/d8"]);
        assert!(read(&[8, 9]).is_empty());
    }

    #[test]
    fn what_is_not_understood_says_nothing() {
        let whole = String::from_utf8(closing(&[7])).expect("a text");
        let wrong = [r#"{"version":1}"#, r#"{"version":1,"disks":{}}"#, r#"{"version":1,"disks":[1,{"closing":{"eject":-1}},{"closing":{"eject":3}}]}"#, "[]", ""];
        for text in wrong.map(String::from).into_iter().chain([whole.replace(":1,", ":2,"), whole.replace("/d7", ""), whole.replace("/d7", "/"), whole.replace('}', "")]) {
            assert!(snapshot(text.as_bytes(), &mut 0).is_none_or(|read| read.closing.is_empty()), "{text}");
        }
        // Not the same as a file with no volumes: what is held stays.
        for text in ["", "[]", "junk", r#"{"version":2,"disks":[]}"#] {
            assert_eq!(snapshot(text.as_bytes(), &mut 0), None, "{text}");
        }
        assert_eq!(snapshot(br#"{"version":1,"disks":[]}"#, &mut 0), Some(Snapshot::default()));
    }

    #[test]
    fn only_files_of_the_volume() {
        let folders = ["/run/media/ann/a-1-p1-4".to_owned()];
        assert!(is_inside(b"/run/media/ann/a-1-p1-4/x\0", &folders));
        for path in [&b"/run/media/ann/a-1-p1-41/x\0"[..], b"/run/media/ann/a-1-p1-4\0", b"/run/media/ann/a-1\0", b"/home/ann/run/media/ann/a-1-p1-4/x\0", b""] {
            assert!(!is_inside(path, &folders));
        }
        assert!(!is_inside(b"/x\0", &[]));
    }

    /// A volume, an app that runs in a scope of its own, and a keeper over both.
    struct Stand {
        runtime: tokio::runtime::Runtime,
        root: PathBuf,
        keeper: Keeper,
        /// What each app was given, as the document portal would say it.
        given: Mutex<HashMap<String, Vec<Vec<u8>>>>,
        events: mpsc::Receiver<Event>,
        news: (mpsc::UnboundedSender<Snapshot>, mpsc::UnboundedReceiver<Snapshot>),
    }

    impl Drop for Stand {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    const APP: &str = "org.example.App";
    const OTHER: &str = "org.example.Other";

    impl Stand {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!("rouge-portal-holds-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            for folder in ["media/v1", "slice", "instances", "report"] {
                fs::create_dir_all(root.join(folder)).expect("a folder");
            }
            let (tell, events) = mpsc::channel(64);
            let places = Places { slice: root.join("slice"), instances: root.join("instances") };
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime");
            let entered = runtime.enter();
            let mut keeper = Keeper::new(places, Some(root.join("report/holds.json")), tell);
            // The check's volumes are folders and no mounts.
            keeper.holds.is_mounted = |_| true;
            drop(entered);
            Self { runtime, root, keeper, given: Mutex::default(), events, news: mpsc::unbounded_channel() }
        }

        fn folder(&self) -> String {
            self.root.join("media/v1").to_str().expect("a text").to_owned()
        }

        fn starts(&self, app: &str) {
            let scope = self.root.join(format!("slice/app-flatpak-{app}-1.scope"));
            fs::create_dir_all(&scope).expect("a scope");
            fs::write(scope.join("cgroup.events"), "populated 1\nfrozen 0\n").expect("its events");
        }

        fn ends(&self, app: &str) {
            fs::write(self.root.join(format!("slice/app-flatpak-{app}-1.scope/cgroup.events")), "populated 0\nfrozen 0\n").expect("its events");
        }

        fn gives(&self, app: &str, file: &str) {
            let path = format!("{}/{file}\0", self.folder()).into_bytes();
            self.given.lock().expect("a lock").entry(app.to_owned()).or_default().push(path);
        }

        fn take(&mut self, event: Event) -> Vec<(String, u64)> {
            let given = &self.given;
            let (keeper, news) = (&mut self.keeper, &mut self.news.1);
            self.runtime.block_on(keeper.take(event, news, |app| {
                let paths = given.lock().expect("a lock").get(&app).cloned().unwrap_or_default();
                async move { Ok(paths) }
            }))
        }

        /// The file says `soon` of the volume, in its number `written`.
        fn soon(&mut self, written: u64) -> Vec<(String, u64)> {
            let volume = Volume { id: "a-p1".into(), folder: self.folder(), is_closing: false, is_soon: true };
            self.take(Event::File(Snapshot { written, volumes: vec![volume], closing: Vec::new() }))
        }

        fn file(&mut self, is_closing: bool) -> Vec<(String, u64)> {
            let folder = self.folder();
            let volume = Volume { id: "a-p1".into(), folder, is_closing, is_soon: false };
            self.take(Event::File(Snapshot { written: 7, volumes: vec![volume], closing: Vec::new() }))
        }

        /// How many handles of this program are on the volume's root.
        fn handles(&self) -> usize {
            let folder = self.folder();
            let fds = fs::read_dir("/proc/self/fd").expect("the handles");
            fds.flatten().filter(|fd| fs::read_link(fd.path()).is_ok_and(|to| to.to_str() == Some(&folder))).count()
        }

        fn asked(&mut self, ticket: Option<u64>, app: Option<&str>, uris: Vec<String>, opened: Option<(&str, &str)>) -> Held {
            let (answer, mut answered) = oneshot::channel();
            let opened = opened.map(|(volume, folder)| (volume.to_owned(), folder.to_owned()));
            self.take(Event::Hold { ticket, app: app.map(str::to_owned), uris, opened, answer });
            answered.try_recv().expect("an answer")
        }

        /// A file of the volume, and one of no drive, on their way to `app`.
        fn hold(&mut self, app: &str) -> (u64, Vec<&'static str>) {
            let uris = vec![format!("file://{}/one", self.folder()), "file:///home/x".into()];
            let held = self.asked(None, Some(app), uris, None);
            (held.ticket, held.words)
        }

        /// A unit that was asked to start an app: with processes, or none any more.
        fn unit(&self, name: &str, is_populated: bool) {
            let unit = self.root.join("slice").join(name);
            fs::create_dir_all(&unit).expect("a unit");
            fs::write(unit.join("cgroup.events"), format!("populated {}\n", u8::from(is_populated))).expect("its events");
        }

        /// The file names no volume.
        fn empty(&mut self) {
            self.take(Event::File(Snapshot { written: 8, ..Snapshot::default() }));
        }

        /// Whether the keeper is woken by itself within a moment.
        fn is_woken(&mut self) -> bool {
            let events = &mut self.events;
            self.runtime.block_on(async { tokio::time::timeout(Duration::from_secs(5), events.recv()).await.is_ok() })
        }

        fn report(&self) -> Json {
            serde_json::from_slice(&fs::read(self.root.join("report/holds.json")).expect("a report")).expect("JSON")
        }
    }

    #[test]
    fn one_handle_a_volume_until_the_last_app_has_ended() {
        let mut stand = Stand::new("two-apps");
        stand.starts(APP);
        stand.starts(OTHER);
        stand.gives(APP, "one");
        stand.gives(APP, "two");
        stand.gives(OTHER, "three");
        stand.file(false);
        assert_eq!(stand.handles(), 1);
        assert_eq!(stand.report(), serde_json::json!({ "version": 1, "written": 7, "holds": [{ "volume": "a-p1", "apps": [APP, OTHER] }] }));
        stand.ends(APP);
        stand.take(Event::Ran);
        assert_eq!(stand.handles(), 1);
        assert_eq!(stand.report()["holds"][0]["apps"], serde_json::json!([OTHER]));
        stand.ends(OTHER);
        stand.take(Event::Ran);
        assert_eq!(stand.handles(), 0);
        assert_eq!(stand.report()["holds"], serde_json::json!([]));
    }

    #[test]
    fn nothing_is_held_for_who_was_given_nothing_of_it_or_does_not_run() {
        let mut stand = Stand::new("nothing");
        stand.starts(APP);
        // A file beside the volume, whose path begins with the volume's.
        let beside = format!("{}1/x\0", stand.folder()).into_bytes();
        stand.given.lock().expect("a lock").insert(APP.into(), vec![beside, b"/home/x\0".to_vec()]);
        stand.gives(OTHER, "three");
        stand.file(false);
        assert_eq!(stand.handles(), 0);
    }

    #[test]
    fn a_volume_may_rest_only_for_its_soon_and_while_nothing_is_held() {
        let mut stand = Stand::new("may-rest");
        let yes = |written| vec![("a-p1".to_owned(), written)];
        assert_eq!(stand.file(false), []);
        assert_eq!(stand.soon(8), yes(8));
        // Given since it was last asked: the portal is asked anew.
        stand.starts(APP);
        stand.gives(APP, "one");
        assert_eq!(stand.soon(9), []);
        assert_eq!(stand.handles(), 1);
        assert_eq!(stand.take(Event::Ran), []);
        // Once more when the last app has ended, and only once.
        stand.ends(APP);
        assert_eq!(stand.take(Event::Ran), yes(9));
        assert_eq!(stand.take(Event::Ran), []);
    }

    #[test]
    fn nothing_is_said_when_it_cannot_be_told() {
        let mut stand = Stand::new("not-told");
        stand.starts(APP);
        let volume = Volume { id: "a-p1".into(), folder: stand.folder(), is_closing: false, is_soon: true };
        let file = || Event::File(Snapshot { written: 8, volumes: vec![volume.clone()], closing: Vec::new() });
        let (keeper, news) = (&mut stand.keeper, &mut stand.news.1);
        stand.runtime.block_on(async {
            assert_eq!(keeper.take(file(), news, |_| async { Err(zbus::Error::Failure("no".into())) }).await, []);
            assert_eq!(keeper.take(file(), news, |_| pending()).await, []);
        });
        // Which apps run cannot be read: nothing is said, and what is held stays.
        stand.gives(APP, "one");
        assert_eq!(stand.soon(9), []);
        fs::rename(stand.root.join("slice"), stand.root.join("gone")).expect("moved");
        stand.given.lock().expect("a lock").clear();
        assert_eq!(stand.soon(10), []);
        assert_eq!(stand.handles(), 1);
    }

    #[test]
    fn the_call_as_the_service_reads_it() {
        let stand = Stand::new("call");
        let socket = stand.root.join("socket");
        let service = std::os::unix::net::UnixListener::bind(&socket).expect("a socket");
        let answered = std::thread::spawn(move || {
            let (mut caller, _) = service.accept().expect("a caller");
            let mut call = Vec::new();
            BufReader::new(&caller).read_until(0, &mut call).expect("a call");
            caller.write_all(b"{\"parameters\":{\"is_soon\":true}}\0").expect("an answer");
            call
        });
        stand.runtime.block_on(may_rest(&socket, "a-p1", 812404000)).expect("said");
        let call = answered.join().expect("the service");
        let (last, call) = call.split_last().expect("a call");
        assert_eq!(*last, 0);
        let call: Json = serde_json::from_slice(call).expect("JSON");
        assert_eq!(call, json!({ "method": "com.rougeos.Disks.MayRest", "parameters": { "volume": "a-p1", "written": 812404000_u64 } }));
    }

    #[test]
    fn an_eject_does_not_wait_for_the_document_portal() {
        let mut stand = Stand::new("eject-first");
        stand.starts(APP);
        let folder = stand.folder();
        let snapshot = |is_closing| {
            let volume = Volume { id: "a-p1".into(), folder: folder.clone(), is_closing, is_soon: false };
            Snapshot { written: 7, volumes: vec![volume], closing: if is_closing { vec![folder.clone()] } else { Vec::new() } }
        };
        // A hold, so that there is a handle to let go of, and then the file's news while the portal is
        // asked and does not answer.
        stand.file(false);
        let held = stand.asked(None, Some(OTHER), vec![format!("file://{folder}/one")], None);
        assert_eq!(held.words, ["held"]);
        stand.news.0.send(snapshot(true)).expect("sent");
        let (keeper, news) = (&mut stand.keeper, &mut stand.news.1);
        stand.runtime.block_on(async {
            keeper.take(Event::File(snapshot(false)), news, |_| pending()).await;
        });
        assert_eq!(stand.handles(), 0);
        let renewals = stand.keeper.renewals.as_mut().expect("not taken");
        assert_eq!(renewals.try_recv().expect("told"), std::slice::from_ref(&folder));
    }

    #[test]
    fn let_go_at_closing_and_held_again_when_it_stays() {
        let mut stand = Stand::new("closing");
        stand.starts(APP);
        stand.gives(APP, "one");
        stand.file(false);
        stand.file(true);
        assert_eq!(stand.handles(), 0);
        // Also with an app that the document portal does not speak of any more.
        stand.given.lock().expect("a lock").clear();
        stand.file(false);
        assert_eq!(stand.handles(), 1);
        stand.take(Event::File(Snapshot::default()));
        assert_eq!(stand.handles(), 0);
        assert!(stand.keeper.holds.apps().is_empty());
    }

    const UNIT: &str = "app-org.example.App@1.service";
    const NEXT: &str = "app-org.example.App@2.service";

    #[test]
    fn what_our_dialog_gives_is_held_for_an_app_that_is_not_seen_too() {
        let mut stand = Stand::new("dialog");
        stand.file(false);
        let held = stand.asked(None, Some(OTHER), vec![format!("file://{}/a%20b", stand.folder())], None);
        assert_eq!(held.words, ["held"]);
        stand.take(Event::Handed(held.ticket, Vec::new()));
        assert_eq!(stand.handles(), 1);
    }

    #[test]
    fn a_file_on_its_way_is_held_while_its_caller_is_there_whatever_the_time() {
        let mut stand = Stand::new("on-the-way");
        stand.keeper.limit = Duration::ZERO;
        stand.file(false);
        let (ticket, words) = stand.hold(APP);
        assert_eq!(words, ["held", "other"]);
        stand.take(Event::Ran);
        assert_eq!(stand.handles(), 1);
        assert_eq!(stand.report()["holds"][0]["apps"], serde_json::json!([APP]));
        // Nothing may rest meanwhile.
        assert_eq!(stand.soon(8), []);
        assert_eq!(stand.take(Event::Left(ticket)), [("a-p1".to_owned(), 8)]);
        assert_eq!(stand.handles(), 0);
    }

    #[test]
    fn a_hold_ends_at_its_limit_once_the_files_went() {
        let mut stand = Stand::new("limit");
        stand.file(false);
        let (ticket, _) = stand.hold(APP);
        stand.take(Event::Handed(ticket, Vec::new()));
        assert_eq!(stand.handles(), 1);
        let (ticket, _) = stand.hold(OTHER);
        stand.keeper.limit = Duration::ZERO;
        stand.take(Event::Handed(ticket, Vec::new()));
        stand.take(Event::Ran);
        assert_eq!(stand.keeper.pending.len(), 1);
    }

    #[test]
    fn an_app_that_is_seen_has_its_own_hold_and_a_second_start_keeps_its() {
        let mut stand = Stand::new("two-starts");
        stand.keeper.limit = Duration::ZERO;
        stand.starts(APP);
        stand.unit(UNIT, true);
        stand.unit(NEXT, true);
        stand.file(false);
        let (first, _) = stand.hold(APP);
        stand.take(Event::Handed(first, vec![UNIT.into()]));
        let (second, _) = stand.hold(APP);
        stand.take(Event::Handed(second, vec![NEXT.into()]));
        assert_eq!(stand.keeper.holds.apps().into_iter().collect::<Vec<_>>(), [APP]);
        // The app that ran ends, and the first start with it: the second is still coming.
        stand.ends(APP);
        stand.unit(UNIT, false);
        stand.take(Event::Ran);
        stand.take(Event::Ran);
        assert_eq!(stand.handles(), 1);
        stand.unit(NEXT, false);
        stand.take(Event::Ran);
        stand.take(Event::Ran);
        assert_eq!(stand.handles(), 0);
    }

    #[test]
    fn only_a_unit_of_the_app_counts() {
        let mut stand = Stand::new("other-unit");
        stand.keeper.limit = Duration::ZERO;
        stand.unit("app-org.example.Other@1.service", true);
        stand.file(false);
        let (ticket, _) = stand.hold(APP);
        stand.take(Event::Handed(ticket, vec!["app-org.example.Other@1.service".into()]));
        stand.take(Event::Ran);
        assert_eq!(stand.handles(), 0);
    }

    #[test]
    fn nothing_held_leaves_nothing_behind() {
        let mut stand = Stand::new("nothing-held");
        stand.file(false);
        let held = stand.asked(None, Some(APP), vec!["file:///home/x".into()], None);
        assert_eq!(held.words, ["other"]);
        assert!(stand.keeper.pending.is_empty());
        // Only asked: nothing is held for it, on the volume or not.
        let held = stand.asked(None, None, vec![format!("file://{}/one", stand.folder())], None);
        assert_eq!(held.words, ["other"]);
        assert!(stand.keeper.pending.is_empty());
        assert_eq!(stand.handles(), 0);
    }

    #[test]
    fn a_name_that_is_no_apps_is_held_and_not_told() {
        let mut stand = Stand::new("no-name");
        stand.file(false);
        assert_eq!(stand.hold("<no app>").1, ["held", "other"]);
        assert_eq!(stand.handles(), 1);
        assert_eq!(stand.report()["holds"][0]["apps"], serde_json::json!([]));
    }

    #[test]
    fn a_volume_that_has_closed_is_told_apart() {
        let mut stand = Stand::new("closed");
        stand.file(false);
        stand.empty();
        let held = stand.asked(None, Some(APP), vec![format!("file://{}/one", stand.folder()), "file:///home/x".into()], None);
        assert_eq!(held.words, ["closed", "other"]);
        assert_eq!(held.closed, [("a-p1".to_owned(), stand.folder())]);
        assert!(stand.keeper.pending.is_empty());
    }

    #[test]
    fn a_folder_with_no_volume_on_it_is_not_held() {
        let mut stand = Stand::new("unmounted");
        stand.file(false);
        stand.keeper.holds.is_mounted = |_| false;
        assert_eq!(stand.hold(APP).1, ["closed", "other"]);
        assert_eq!(stand.handles(), 0);
        assert!(stand.keeper.pending.is_empty());
        let plain = stand.folder();
        stand.keeper.holds.is_mounted = holds::is_mounted;
        assert!(!stand.keeper.holds.is_there(&plain));
        assert!(stand.keeper.holds.is_there("/proc"));
    }

    #[test]
    fn a_volume_that_was_opened_again_outlives_an_older_file() {
        let mut stand = Stand::new("opened-again");
        stand.file(false);
        let folder = stand.folder();
        stand.empty();
        let uris = vec![format!("file://{folder}/one")];
        let held = stand.asked(None, Some(APP), uris.clone(), Some(("a-p1", &folder)));
        assert_eq!(held.words, ["held"]);
        stand.empty();
        assert_eq!(stand.handles(), 1);
        // And not for ever.
        stand.keeper.ahead.values_mut().for_each(|(_, until)| *until = Instant::now());
        stand.take(Event::Ran);
        assert_eq!(stand.handles(), 0);
    }

    #[test]
    fn a_volume_that_is_closing_is_not_held_however_it_was_opened() {
        let mut stand = Stand::new("closing-opened");
        let volume = Volume { id: "a-p1".into(), folder: "/old".into(), is_closing: true, is_soon: false };
        stand.take(Event::File(Snapshot { written: 7, volumes: vec![volume], closing: Vec::new() }));
        let folder = stand.folder();
        let held = stand.asked(None, Some(APP), vec![format!("file://{folder}/one")], Some(("a-p1", &folder)));
        assert_eq!(held.words, ["closed"]);
        assert_eq!(stand.handles(), 0);
    }

    #[test]
    fn what_is_forgotten_first_is_the_oldest_that_is_not_open() {
        let mut stand = Stand::new("forgotten");
        let volume = |folder: String| Volume { id: "a-p1".into(), folder, is_closing: false, is_soon: false };
        let open = volume("/a".into());
        let mut file = |volumes: Vec<Volume>| drop(stand.take(Event::File(Snapshot { written: 7, volumes, closing: Vec::new() })));
        for number in 0..MOST_SEEN * 2 {
            file(vec![open.clone(), volume(format!("/b{number:04}"))]);
        }
        assert_eq!(stand.keeper.seen.len(), MOST_SEEN);
        assert!(stand.keeper.seen.iter().any(|(folder, _)| folder == "/a"));
        assert!(stand.keeper.seen.iter().all(|(folder, _)| folder != "/b0000"));
    }

    #[test]
    fn what_cannot_be_watched_is_looked_at_again() {
        let mut stand = Stand::new("blind");
        stand.keeper.wakes.blind();
        stand.keeper.limit = Duration::from_millis(50);
        stand.unit(UNIT, true);
        stand.file(false);
        let (ticket, _) = stand.hold(APP);
        stand.take(Event::Handed(ticket, vec![UNIT.into()]));
        assert!(stand.is_woken());
    }

    #[test]
    fn what_runs_is_read_again_when_it_could_not_be() {
        let mut stand = Stand::new("unread");
        stand.file(false);
        let (ticket, _) = stand.hold(APP);
        stand.keeper.limit = Duration::from_millis(50);
        fs::rename(stand.root.join("slice"), stand.root.join("gone")).expect("moved");
        stand.take(Event::Handed(ticket, Vec::new()));
        assert!(stand.keeper.is_owed);
        assert!(stand.is_woken());
    }

    #[test]
    fn an_app_without_a_scope_is_known_by_flatpaks_folder() {
        let mut stand = Stand::new("instance");
        let instance = stand.root.join("instances/1234");
        fs::create_dir_all(&instance).expect("a folder");
        fs::write(instance.join("info"), format!("[Application]\nname={APP}\nruntime=x\n")).expect("its file");
        let mut process = std::process::Command::new("sleep").arg("60").spawn().expect("a process");
        fs::write(instance.join("pid"), process.id().to_string()).expect("its number");
        stand.gives(APP, "one");
        stand.file(false);
        assert_eq!(stand.handles(), 1);
        process.kill().expect("ended");
        // Also before anybody has waited for it.
        let pid = rustix::process::Pid::from_child(&process);
        waitid(WaitId::Pid(pid), WaitIdOptions::EXITED | WaitIdOptions::NOWAIT).expect("ended");
        stand.take(Event::Ran);
        assert_eq!(stand.handles(), 0);
        process.wait().expect("ended");
    }

    /// Another program put a pipe where Flatpak writes: nothing waits for it, and the app that runs is known.
    #[test]
    fn a_pipe_among_flatpaks_files_is_not_waited_for() {
        let stand = Stand::new("pipe");
        let instances = stand.root.join("instances");
        for (name, file) in [("1", "info"), ("2", "pid")] {
            fs::create_dir_all(instances.join(name)).expect("a folder");
            fs::write(instances.join(name).join("info"), format!("[Application]\nname={OTHER}\n")).expect("its file");
            let pipe = instances.join(name).join(file);
            let _ = fs::remove_file(&pipe);
            rustix::fs::mknodat(rustix::fs::CWD, &pipe, rustix::fs::FileType::Fifo, rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR, 0).expect("a pipe");
        }
        stand.starts(APP);
        let apps = running(&Places { slice: stand.root.join("slice"), instances }).expect("a slice");
        assert_eq!(apps.keys().collect::<Vec<_>>(), [APP]);
    }

    async fn heard(events: &mut mpsc::Receiver<Event>) -> bool {
        matches!(tokio::time::timeout(Duration::from_secs(10), events.recv()).await, Ok(Some(Event::Ran)))
    }

    /// The end of a process and of a scope is told, without anything else that happens.
    #[test]
    fn an_end_is_told() {
        let stand = Stand::new("ends");
        stand.starts(APP);
        let instance = stand.root.join("instances/1");
        fs::create_dir_all(&instance).expect("a folder");
        fs::write(instance.join("info"), format!("[Application]\nname={OTHER}\n")).expect("its file");
        let mut process = std::process::Command::new("sleep").arg("60").spawn().expect("a process");
        fs::write(instance.join("pid"), process.id().to_string()).expect("its number");
        let places = Places { slice: stand.root.join("slice"), instances: stand.root.join("instances") };
        stand.runtime.block_on(async {
            let (tell, mut events) = mpsc::channel(8);
            let mut wakes = Wakes::new(tell);
            let apps = running(&places).expect("a slice");
            assert!(wakes.watch(&apps[APP]));
            assert!(wakes.watch(&apps[OTHER]));
            assert!(!wakes.watch(&apps[APP]) && !wakes.watch(&apps[OTHER]));
            stand.ends(APP);
            assert!(heard(&mut events).await, "a scope's end");
            while events.try_recv().is_ok() {}
            process.kill().expect("ended");
            assert!(heard(&mut events).await, "a process's end");
            process.wait().expect("ended");
        });
    }

}
