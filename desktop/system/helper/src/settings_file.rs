//! The families of the desktop's own settings files, in `~/config/desktop`: what the person has
//! set, as the source of each, and the writes that change one key of it.
//!
//! - `appearance.settings`, `appearance.json`. The file, and what is read of one that is not as it
//!   should be, are the portal service's (desktop/portal/README.md): that program only reads it,
//!   this one writes it.
//! - `keyboard.settings`, `keyboard.json`: which key is for shortcuts (D257), which the portal service
//!   and the compositor read, and the ways to type that the person has added (T1922), which the
//!   compositor does.
//! - `screen.settings`, `screen.json`: how long with no input until the screen locks (T2205). The
//!   compositor reads it.
//! - `display.settings`, `screen-size.json`: each monitor's chosen size (T3209; not
//!   `screen.settings`, above). The source and its writes are displays.rs.
//! - `network.settings`, `network.json`: whether the desktop looks for sign-in pages (T2160). A
//!   file of this one that cannot be taken is told as not known, never as nothing set.
//! - `reopen.settings`, `reopen.json`: whether the apps that were open are opened again at the next
//!   sign-in (T1806). Nothing set is yes. The desktop's program reads it and tells the compositor.
//! - `wallpaper.settings`, `wallpaper.json`: the desktop's picture (T1528). The compositor reads it.
//!   What a write of it names is a file to make a copy of first: wallpaper.rs.
//!
//! A write is made under a lock on the folder: the file is read again there, one key is changed, and
//! a new file is renamed over the old one. So two writers lose nothing of each other's, and a disk
//! that is full leaves the old file as it was. A file that cannot be taken as it is (not a JSON
//! object, too large, a link, a pipe) is put aside as `NAME.broken` and never followed or written
//! through: otherwise nobody could change anything after a crash had cut it short.
//!
//! One thread watches and reads, the input's writes. Nothing polls.
//!
//! The accent can follow the wallpaper, which takes writes of two of these files at once: accent.rs.
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread::sleep;
use std::time::{Duration, Instant};

use rustix::fs::{FlockOperation, Mode, OFlags, flock, open};
use rustix::io::Errno;
use rustix::time::{TimerfdClockId, TimerfdFlags, timerfd_create};
use serde_json::{Map, Value as Json, json};

use crate::storage::Watch;
use crate::{input, lines, wallpaper};

/// One family: its file, its source, and what each key takes.
pub struct Kind {
    family: &'static str,
    source: &'static str,
    file: &'static str,
    /// Whether the value is one that the key takes. None for a key that is not one of ours.
    takes: fn(&str, &Json) -> Option<bool>,
    /// A file that is there and cannot be taken, or a key of ours in it with a value it does not
    /// take, is told as not known: "nothing set" would mean a choice the person may not have made.
    is_unknown_when_bad: bool,
    /// What is told of the keys that are set, in this folder. The last is the whole file, where one is
    /// there: that there is one says something too.
    told: Told,
}

type Told = fn(&Path, &Map<String, Json>, Option<&Map<String, Json>>) -> Map<String, Json>;

pub const APPEARANCE: Kind = Kind { family: "appearance", source: "appearance.settings", file: "appearance.json", takes: appearance, is_unknown_when_bad: false, told: as_set };
pub const KEYBOARD: Kind = Kind { family: "keyboard", source: "keyboard.settings", file: "keyboard.json", takes: keyboard, is_unknown_when_bad: false, told: as_set };
pub const SCREEN: Kind = Kind { family: "screen", source: "screen.settings", file: "screen.json", takes: screen, is_unknown_when_bad: false, told: as_set };
/// (Its keys are monitors' ids, so no key is one to be told as set or not: displays.rs.)
pub const DISPLAY: Kind = Kind { family: "display", source: "display.settings", file: "screen-size.json", takes: |_, _| None, is_unknown_when_bad: false, told: as_set };
pub const NETWORK: Kind = Kind { family: "network", source: "network.settings", file: "network.json", takes: network, is_unknown_when_bad: true, told: as_set };
pub const REOPEN: Kind = Kind { family: "reopen", source: "reopen.settings", file: "reopen.json", takes: reopen, is_unknown_when_bad: false, told: as_set };
pub const WALLPAPER: Kind =
    Kind { family: "wallpaper", source: "wallpaper.settings", file: "wallpaper.json", takes: wallpaper::takes, is_unknown_when_bad: false, told: wallpaper::told };

/// The portal service takes no larger file.
const MAX: u64 = 16 * 1024;
/// The compositor reads no more ways to type (desktop/compositor/src/typing.rs, `LISTED`).
const METHODS: usize = 16;
/// The shortest time between two reads, however often the file is written.
const PAUSE: Duration = Duration::from_millis(100);
/// How long a write waits for another writer to finish.
const LOCK_WAIT: Duration = Duration::from_secs(2);

/// The folder of the desktop's own settings (specs/04-state-model.md, section 9.3).
pub fn folder() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    home.is_absolute().then(|| home.join("config/desktop"))
}

pub fn run(kind: &'static Kind) -> ExitCode {
    run_with(kind, |folder, line| write_line(kind, folder, &line), || std::process::exit(0))
}

/// The same with what is done with each line of the input, and at its end.
pub fn run_with(kind: &'static Kind, mut on_line: impl FnMut(&Path, Vec<u8>) + Send + 'static, on_end: impl FnOnce() + Send + 'static) -> ExitCode {
    let family = kind.family;
    let Some(folder) = folder() else {
        eprintln!("kit-system: {family}: no HOME, so no file to read");
        lines::send(&json!({ "source": kind.source, "state": "noService" }));
        input::spawn(|_| true, || std::process::exit(0));
        loop {
            std::thread::park();
        }
    };
    let written = folder.clone();
    input::spawn(
        move |line| {
            on_line(&written, line);
            true
        },
        on_end,
    );
    let Err(e) = follow(kind, &folder);
    eprintln!("kit-system: {family}: cannot watch {}: {e}", folder.display());
    ExitCode::FAILURE
}

/// Writes the source's value, and again at each change. A file that cannot be taken changes
/// nothing: what was last understood stays, and at the start that is nothing set. Where the kind
/// says so it is told as not known instead, until a file can be taken again.
fn follow(kind: &Kind, folder: &Path) -> Result<std::convert::Infallible, Errno> {
    // Never armed: the watch is the storage family's, which also waits for a time.
    let timer = timerfd_create(TimerfdClockId::Boottime, TimerfdFlags::CLOEXEC)?;
    let file = folder.join(kind.file);
    let mut set = Map::new();
    let mut whole = None;
    let mut is_known = true;
    let mut last = String::new();
    let mut said = String::new();
    loop {
        // Watched first and read second: a change between the two is an event already waiting.
        let watch = Watch::new(&file)?;
        let started = Instant::now();
        let why = match read(&file) {
            Found::NoFolder if kind.is_unknown_when_bad => "a part of its path is not a folder".into(),
            Found::None | Found::NoFolder => {
                set = Map::new();
                whole = None;
                is_known = true;
                String::new()
            }
            Found::File(object) => {
                set = understood(kind, &object);
                is_known = !kind.is_unknown_when_bad || !object.iter().any(|(key, value)| (kind.takes)(key, value) == Some(false));
                whole = Some(object);
                String::new()
            }
            Found::Broken(why) | Found::Unread(why) => why,
        };
        if !why.is_empty() {
            is_known &= !kind.is_unknown_when_bad;
            if why != said {
                let then = if kind.is_unknown_when_bad { "its value is not known" } else { "nothing is changed" };
                eprintln!("kit-system: {}: {}: {then}: {why}", kind.family, kind.file);
            }
        }
        said = why;
        let line = if is_known {
            json!({ "source": kind.source, "state": "value", "value": (kind.told)(folder, &set, whole.as_ref()) })
        } else {
            json!({ "source": kind.source, "state": "unknown" })
        };
        let text = line.to_string();
        if text != last {
            lines::send(&line);
            last = text;
        }
        watch.wait(&timer)?;
        sleep(PAUSE.saturating_sub(started.elapsed()));
    }
}

fn as_set(_: &Path, set: &Map<String, Json>, _: Option<&Map<String, Json>>) -> Map<String, Json> {
    set.clone()
}

/// What is in the file's place.
pub enum Found {
    None,
    /// No file, because something in its path is not a folder.
    NoFolder,
    File(Map<String, Json>),
    /// Something that a write puts aside.
    Broken(String),
    /// Something that may be whole: a write leaves it alone.
    Unread(String),
}

impl Kind {
    pub fn source(&self) -> &'static str {
        self.source
    }

    /// What `folder` has of this family.
    pub fn read(&self, folder: &Path) -> Found {
        read(&folder.join(self.file))
    }
}

fn read(path: &Path) -> Found {
    // No link is followed, and a pipe is opened without waiting for a writer.
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = match open(path, flags, Mode::empty()) {
        Ok(file) => File::from(file),
        Err(Errno::NOENT) => return Found::None,
        Err(Errno::NOTDIR) => return Found::NoFolder,
        Err(Errno::LOOP) => return Found::Broken("it is a link".into()),
        // What a socket answers.
        Err(Errno::NXIO) => return Found::Broken("it is not a plain file".into()),
        Err(e) => return Found::Unread(e.to_string()),
    };
    match file.metadata() {
        Ok(data) if data.is_file() => {}
        Ok(data) if data.is_dir() => return Found::Unread("it is a folder".into()),
        Ok(_) => return Found::Broken("it is not a plain file".into()),
        Err(e) => return Found::Unread(e.to_string()),
    }
    let mut text = Vec::new();
    if let Err(e) = file.take(MAX + 1).read_to_end(&mut text) {
        return Found::Unread(e.to_string());
    }
    if text.len() as u64 > MAX {
        return Found::Broken(format!("it is over {MAX} bytes"));
    }
    match serde_json::from_slice(&text) {
        Ok(object) => Found::File(object),
        Err(_) => Found::Broken("it is not a JSON object".into()),
    }
}

fn appearance(key: &str, value: &Json) -> Option<bool> {
    let word = value.as_str();
    Some(match key {
        "colorScheme" => matches!(word, Some("dark" | "light")),
        "accentColor" => word
            .and_then(|word| word.strip_prefix('#'))
            .is_some_and(|digits| digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit())),
        "contrast" => matches!(word, Some("high" | "normal")),
        "isMotionReduced" | "isColoringOtherApps" | "accentFollowsWallpaper" => value.is_boolean(),
        _ => return None,
    })
}

fn keyboard(key: &str, value: &Json) -> Option<bool> {
    Some(match key {
        "shortcutKey" => matches!(value.as_str(), Some("command" | "control")),
        "methods" => value.as_array().is_some_and(|list| list.len() <= METHODS && list.iter().enumerate().all(|(n, method)| is_method(method) && !list[..n].contains(method))),
        // The compositor takes it out once it is done.
        "isForgettingWords" => *value == Json::Bool(true),
        _ => return None,
    })
}

/// A typing method, or a layout. Which ones there are is the compositor's to know: it passes over the rest.
fn is_method(method: &Json) -> bool {
    let is_name = |name: &Json| name.as_str().is_some_and(|n| (1..=64).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)));
    let Some(method) = method.as_object() else { return false };
    let is_whole = match method.len() {
        1 => method.contains_key("typing") || method.contains_key("layout"),
        2 => method.contains_key("layout") && method.contains_key("variant"),
        _ => false,
    };
    is_whole && method.values().all(is_name)
}

/// The compositor takes these, and reads anything else as ten minutes (unused.rs).
fn screen(key: &str, value: &Json) -> Option<bool> {
    (key == "lockAfter").then(|| value.as_str() == Some("never") || value.as_u64().is_some_and(|s| (30..=86400).contains(&s)))
}

fn network(key: &str, value: &Json) -> Option<bool> {
    (key == "isSignInCheckOn").then(|| value.is_boolean())
}

fn reopen(key: &str, value: &Json) -> Option<bool> {
    (key == "isReopeningApps").then(|| value.is_boolean())
}

/// The keys of ours that are set to something understood. Every other is the default.
fn understood(kind: &Kind, object: &Map<String, Json>) -> Map<String, Json> {
    let ours = object.iter().filter(|(key, value)| (kind.takes)(key, value) == Some(true));
    ours.map(|(key, value)| (key.clone(), value.clone())).collect()
}

/// One line of the input: `{"write":SOURCE,"id":N,"value":{KEY:VALUE}}`.
fn write_line(kind: &Kind, folder: &Path, line: &[u8]) {
    let Some((id, change)) = asked(kind, line) else {
        return;
    };
    let change = change.filter(|(key, value)| fits(kind, key, value));
    answer(kind, id, change.map(|(key, value)| write(kind, folder, &[(&key, value)])));
}

/// Whether a write may name this key with this value. Null is the default, of a key that is ours.
pub fn fits(kind: &Kind, key: &str, value: &Json) -> bool {
    (kind.takes)(key, value).is_some_and(|fits| fits || value.is_null())
}

/// The number of the write that `line` asks for, and the one key it names with its value. None:
/// the line is not a write of this source.
pub fn asked(kind: &Kind, line: &[u8]) -> Option<(u64, Option<(String, Json)>)> {
    let mut message = serde_json::from_slice::<Json>(line).ok()?;
    let id = message["id"].as_u64()?;
    if message["write"].as_str()? != kind.source {
        return None;
    }
    let change = match message["value"].take() {
        Json::Object(value) if value.len() == 1 => value.into_iter().next(),
        _ => None,
    };
    Some((id, change))
}

/// Answers the write `id`. None: what it asked for is not one that the source takes.
pub fn answer(kind: &Kind, id: u64, end: Option<Result<(), Failure>>) {
    let (result, detail) = match end {
        None => ("invalid", String::new()),
        Some(Ok(())) => ("done", String::new()),
        Some(Err(failure)) => failure,
    };
    let mut answer = json!({ "source": kind.source, "write": id, "result": result });
    if !detail.is_empty() {
        answer["detail"] = detail.into();
    }
    lines::send(&answer);
}

/// A write's result other than `done`, and its detail.
pub type Failure = (&'static str, String);

pub fn unavailable(e: impl std::fmt::Display) -> Failure {
    ("unavailable", e.to_string())
}

pub fn refused(e: impl std::fmt::Display) -> Failure {
    ("refused", e.to_string())
}

/// Makes `folder` where there is none. The one it is in is not made: `~/config` is the base
/// system's to make.
pub fn make_folder(folder: &Path) -> Result<(), Failure> {
    match fs::create_dir(folder) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => Err(unavailable(format!("no folder for the file: {e}"))),
        _ => Ok(()),
    }
}

/// Sets each key to its value, or takes it out of the file with null.
pub fn write(kind: &Kind, folder: &Path, changes: &[(&str, Json)]) -> Result<(), Failure> {
    make_folder(folder)?;
    let held = lock(folder)?;
    if let Some(staged) = stage(kind, folder, changes, false)? {
        staged.commit()?;
        sync(kind, folder, &held);
    }
    Ok(())
}

/// A file's new content, whole and on the disk under another name, until it takes the file's. Two
/// of them are made before either takes its place (accent.rs). One that is dropped leaves nothing.
pub struct Staged {
    family: &'static str,
    name: &'static str,
    new: PathBuf,
    file: PathBuf,
    /// Why what is there now is put aside.
    broken: Option<String>,
}

/// Prepares the file with `changes`. The caller holds the folder's lock, until it has committed.
/// None: nothing is to be written. `is_made`: a file is made where there is none, though it says
/// nothing: that it is there does.
pub fn stage(kind: &Kind, folder: &Path, changes: &[(&str, Json)], is_made: bool) -> Result<Option<Staged>, Failure> {
    let Kind { family, file: name, .. } = *kind;
    let file = folder.join(name);
    let (mut object, broken, is_there) = match read(&file) {
        Found::None | Found::NoFolder => (Map::new(), None, false),
        Found::File(object) => (object, None, true),
        Found::Broken(why) => (Map::new(), Some(why), true),
        Found::Unread(why) => return Err(unavailable(format!("{name} cannot be read: {why}"))),
    };
    // What changes nothing writes nothing: no new file, no signal to every app.
    let is_so = changes.iter().all(|(key, value)| match object.get(*key) {
        Some(now) => now == value,
        None => value.is_null(),
    });
    if is_so && broken.is_none() && (is_there || !is_made) {
        return Ok(None);
    }
    for (key, value) in changes {
        if value.is_null() {
            object.remove(*key);
        } else {
            object.insert((*key).into(), value.clone());
        }
    }
    let mut text = Json::Object(object).to_string();
    text.push('\n');
    if text.len() as u64 > MAX {
        return Err(refused(format!("{name} would be over {MAX} bytes")));
    }
    let new = folder.join(format!(".{name}.new"));
    // Left by a writer that was ended: under the lock nobody else is at it.
    let _ = fs::remove_file(&new);
    let staged = Staged { family, name, new, file, broken };
    make(&staged.new, text.as_bytes()).map_err(refused)?;
    Ok(Some(staged))
}

impl Staged {
    pub fn commit(self) -> Result<(), Failure> {
        let Staged { family, name, new, file, broken } = &self;
        if let Some(why) = broken {
            // A second name for what is there, so that the file's name is never without a file.
            let aside = file.with_file_name(format!("{name}.broken"));
            let _ = fs::remove_file(&aside);
            fs::hard_link(file, &aside).map_err(refused)?;
            eprintln!("kit-system: {family}: {name}: {why}; kept as {name}.broken");
        }
        fs::rename(new, file).map_err(refused)
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        // Gone already once it has taken the file's place.
        let _ = fs::remove_file(&self.new);
    }
}

/// The new name is on the disk too. The change is made whatever this says.
pub fn sync(kind: &Kind, folder: &Path, held: &File) {
    if let Err(e) = held.sync_all() {
        eprintln!("kit-system: {}: {}: {e}", kind.family, folder.display());
    }
}

/// The new file, whole and on the disk before it takes the old one's name.
fn make(path: &Path, text: &[u8]) -> io::Result<()> {
    let mut file = File::create_new(path)?;
    file.write_all(text)?;
    file.sync_all()
}

/// The lock every writer takes: on the folder, so that nothing is made for it. Dropping the folder
/// gives it back. Only this family's writes wait for it: each family is a process of its own.
pub fn lock(folder: &Path) -> Result<File, Failure> {
    // Opened as a folder only: a pipe in its place would hold the thread until somebody wrote to it.
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let held = File::from(open(folder, flags, Mode::empty()).map_err(unavailable)?);
    let end = Instant::now() + LOCK_WAIT;
    loop {
        match flock(&held, FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => return Ok(held),
            Err(Errno::WOULDBLOCK) if Instant::now() < end => sleep(Duration::from_millis(5)),
            Err(Errno::WOULDBLOCK) => return Err(unavailable("another writer holds the file")),
            Err(e) => return Err(unavailable(e)),
        }
    }
}
