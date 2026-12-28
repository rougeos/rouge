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
mod holds;
mod running;

use std::collections::HashMap;
use std::future::{Future, pending};
use std::io;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

use serde_json::{Value as Json, json};
use tokio::net::UnixStream;
use tokio::sync::mpsc;
use zbus::Connection;
use zbus::proxy::{Builder, CacheProperties, MethodFlags};

use crate::say;
use crate::store::{Log, Watch, read};

use holds::{Holds, Volume};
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

/// What the task that holds hears of.
pub enum Event {
    File(Snapshot),
    /// Our file dialog gave an app these (`file://` URIs).
    Gave(String, Vec<String>),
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

/// Sends what the file says of open and closing volumes, at each change of that, for ever.
pub fn follow(folder: &Path, mut watched: io::Result<Watch>, tell: &mpsc::Sender<Event>) {
    let (mut file_log, mut folder_log) = (Log::default(), Log::default());
    let (mut last, mut told) = (0, None);
    loop {
        // Watched first and read second: a change between the two is an event already waiting.
        // No file, or one that is not understood, says of nothing that it is closing.
        let text = read(&folder.join(FILE), MAX);
        file_log.say(ABOUT, text.as_ref().err().cloned().unwrap_or_default());
        let now = snapshot(&text.ok().flatten().unwrap_or_default(), &mut last);
        if !now.closing.is_empty() || told.as_ref() != Some(&now.volumes) {
            told = Some(now.volumes.clone());
            if tell.blocking_send(Event::File(now)).is_err() {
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
fn snapshot(text: &[u8], last: &mut u64) -> Snapshot {
    let state: Json = serde_json::from_slice(text).unwrap_or_default();
    let list = |of: &Json, key: &str| of.get(key).and_then(Json::as_array).cloned().unwrap_or_default();
    let number = |of: &Json, key: &str| of.get(key).and_then(Json::as_u64);
    let word = |of: &Json, key: &str| of.get(key).and_then(Json::as_str).map(str::to_owned);
    if number(&state, "version") != Some(1) {
        return Snapshot::default();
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
    now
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
}

impl Keeper {
    pub fn new(places: Places, report: Option<PathBuf>, tell: mpsc::Sender<Event>) -> Self {
        Self { holds: Holds::default(), wakes: Wakes::new(tell), places, report, snapshot: Snapshot::default(), reported: String::new() }
    }

    /// `documents`: the paths that an app was given, as the document portal has them. Returns the
    /// volumes that may rest, each with the number of the file that was read.
    pub async fn take<F, Asked>(&mut self, event: Event, documents: F) -> Vec<(String, u64)>
    where
        F: Fn(String) -> Asked,
        Asked: Future<Output = zbus::Result<Vec<Vec<u8>>>>,
    {
        let is_file = matches!(event, Event::File(_));
        match event {
            Event::File(snapshot) => {
                self.snapshot = snapshot;
                // First: an eject waits for this.
                self.holds.follow(&self.snapshot.volumes);
            }
            // (One that does not run, as an app outside a sandbox, is let go of again in `settle`.)
            Event::Gave(app, uris) => {
                let paths: Vec<_> = uris.iter().map(|uri| path_of(uri)).collect();
                for volume in &self.snapshot.volumes {
                    if paths.iter().any(|path| is_of(path, &volume.folder)) {
                        self.holds.add(volume, &app);
                    }
                }
            }
            Event::Ran => {}
        }
        let mut released = self.settle();
        if !is_file && released.is_empty() {
            return Vec::new();
        }
        let is_answered = match tokio::time::timeout(LOOK, self.look(documents)).await {
            Ok(Ok(())) => true,
            // (No names of files or apps in the log.)
            Ok(Err(error)) => {
                say(format_args!("a drive stays open: the document portal says: {error}"));
                false
            }
            Err(_) => {
                say("a drive stays open: the document portal does not answer");
                false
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
        // Where it cannot be read which apps run, everything stays held.
        while let Some(apps) = running(&self.places) {
            released.extend(self.holds.keep(|app| apps.contains_key(app)));
            let mut is_new = false;
            for app in self.holds.apps() {
                if let Some(signs) = apps.get(app) {
                    is_new |= self.wakes.watch(signs);
                }
            }
            if !is_new {
                break;
            }
        }
        let report = self.holds.report(self.snapshot.written);
        if let Some(file) = self.report.as_ref().filter(|_| report != self.reported) {
            let new = file.with_extension("new");
            match std::fs::write(&new, &report).and_then(|()| std::fs::rename(&new, file)) {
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
pub async fn run(bus: Connection, mut keeper: Keeper, mut events: mpsc::Receiver<Event>) -> String {
    while let Some(event) = events.recv().await {
        let closing = match &event {
            Event::File(snapshot) => snapshot.closing.clone(),
            _ => Vec::new(),
        };
        for (volume, written) in keeper.take(event, |app| given(&bus, app)).await {
            // Not waited for: an eject comes next.
            tokio::spawn(async move {
                if let Ok(Err(error)) = tokio::time::timeout(LOOK, may_rest(Path::new(SOCKET), &volume, written)).await {
                    say(format_args!("a drive stays open: the disk service cannot be told: {error}"));
                }
            });
        }
        if closing.is_empty() {
            continue;
        }
        match tokio::time::timeout(LIMIT, renew(&bus, &closing)).await {
            Ok(Ok(())) => {}
            // (No names of files or apps in the log.)
            Ok(Err(error)) => say(format_args!("the document portal may still hold a disk: {error}")),
            Err(_) => say("the document portal may still hold a disk: it does not answer"),
        }
    }
    pending().await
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
            let folders = snapshot(state.to_string().as_bytes(), &mut 0).closing;
            if !folders.is_empty() {
                seen.push((example["name"].as_str().expect("a name").to_owned(), folders));
            }
        }
        let first = "/run/media/ann/3f9a1c2b-41-p1-417";
        let one = |name: &str, folder: &str| (name.to_owned(), vec![folder.to_owned()]);
        // The base's two newer examples of a closing, once its file has them.
        for newer in ["state-closing-asking", "state-closing-writing"] {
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
        assert_eq!(snapshot(&closing(&[7]), &mut last).closing, ["/d7"]);
        assert!(snapshot(&closing(&[7]), &mut last).closing.is_empty());
        assert_eq!(snapshot(&closing(&[9, 7, 8]), &mut last).closing, ["/d9", "/d8"]);
        assert!(snapshot(&closing(&[8, 9]), &mut last).closing.is_empty());
    }

    #[test]
    fn what_is_not_understood_says_nothing() {
        let whole = String::from_utf8(closing(&[7])).expect("a text");
        let wrong = [r#"{"version":1}"#, r#"{"version":1,"disks":{}}"#, r#"{"version":1,"disks":[1,{"closing":{"eject":-1}},{"closing":{"eject":3}}]}"#, "[]", ""];
        for text in wrong.map(String::from).into_iter().chain([whole.replace(":1,", ":2,"), whole.replace("/d7", ""), whole.replace("/d7", "/"), whole.replace('}', "")]) {
            assert!(snapshot(text.as_bytes(), &mut 0).closing.is_empty(), "{text}");
        }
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
        _events: mpsc::Receiver<Event>,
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
            let keeper = Keeper::new(places, Some(root.join("report/holds.json")), tell);
            drop(entered);
            Self { runtime, root, keeper, given: Mutex::default(), _events: events }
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
            let keeper = &mut self.keeper;
            self.runtime.block_on(keeper.take(event, |app| {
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
        let keeper = &mut stand.keeper;
        stand.runtime.block_on(async {
            assert_eq!(keeper.take(file(), |_| async { Err(zbus::Error::Failure("no".into())) }).await, []);
            assert_eq!(keeper.take(file(), |_| pending()).await, []);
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

    #[test]
    fn what_our_dialog_gives_is_held_at_once() {
        let mut stand = Stand::new("dialog");
        stand.starts(APP);
        stand.file(false);
        assert_eq!(stand.handles(), 0);
        let uri = format!("file://{}/a%20b", stand.folder());
        stand.take(Event::Gave(APP.into(), vec![uri.clone()]));
        assert_eq!(stand.handles(), 1);
        // For an app that runs in no scope of Flatpak's, one outside a sandbox, nothing is.
        stand.take(Event::Gave(OTHER.into(), vec![uri]));
        assert_eq!(stand.keeper.holds.apps().into_iter().collect::<Vec<_>>(), [APP]);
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
