//! The image of an environment: which one the system makes environments from,
//! and its download into the engine's store, with how far it is (spec 43). It
//! starts when the environment is made, unless the line is metered (task
//! T2986), and in any case at the first use.
//!
//! A download is one call to the engine's compatibility API, which says how far
//! each layer is. What says that the image is there is written only once the
//! engine says so itself, so a download that is cut off leaves "not there" and
//! the next try takes up the layers already stored.
//!
//! Only `serve` downloads, and what runs is kept in its memory. The file
//! `fetch-<id>` says that a download is wanted, or why one failed; it is
//! written and removed with the environment's lock. A file that says
//! "fetching" with no download in memory is one that a `serve` which ended left
//! behind.
//!
//! One that has received nothing for `QUIET` while there are bytes to come, or
//! an answer to wait for, is said to wait for the network (T3010). After
//! `DROP` its pull is dropped and asked for anew, as a connection that died
//! says nothing; one that received bytes and then fails for lack of network is
//! asked for again after `WAITS`. Both until `GIVE_UP` after the last byte,
//! when it has failed with "no_network" and stays wanted: a `List` then tries
//! it after `AGAIN`.
//!
//! The file `fetch-wanted` beside the record says that the image is still to be
//! downloaded without anyone asking again: "new" until it was tried once,
//! "tried" after. It is there from the making of a new environment, and from
//! the start of every download. It goes when the image is there, when the
//! person stops or removes the environment, and when a download ends in any way
//! but "no_network": the retry is then the person's. One that was cut off with
//! its `serve` (a restart, a sign-out) keeps it. While it is there, `serve`
//! tries once when it starts, and a `List` tries what is still "new"; neither
//! on a metered line, where what `serve` finds at its start is "new" again, so
//! that a `List` tries it once the line is another. An environment without the file, as all from before it,
//! is downloaded at its first use.

use crate::record::{Person, Record, Res, dev_mode_of, new_id};
use crate::watch::{self, Downloads};
use crate::{life, link, needs_image, start, state};
use serde_json::{Value, json};
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// The one place that names the images a new environment can start from: the
/// header line, a line `ID IMAGE NAME` for each, in the order to show them, and
/// one line `default ID`. IMAGE is the full name with its registry. A line
/// `past IMAGE NAME` keeps the name of one that is no longer offered.
pub const NAMED: &str = "/usr/share/rouge-environments/image";
const HEADER: &str = "rouge-environment-image 2";
/// Where the network's service says what the line is.
const NETWORK: &str = "/run/rouge/network/state.json";
/// The most entries of the list.
const IMAGES: usize = 16;
/// How long the engine may say nothing while nothing is awaited: unpacking a
/// large layer is silent.
const SILENCE: Duration = Duration::from_secs(600);
/// How long nothing may arrive before `List` says that the network is awaited.
const QUIET: Duration = Duration::from_secs(15);
/// How long nothing of that may arrive before the pull is dropped.
const DROP: Duration = Duration::from_secs(120);
/// How long after its last byte a download ends, or after its start where it
/// has none.
const GIVE_UP: Duration = Duration::from_secs(600);
/// How long to wait before each next try after an outage; the last one stays.
const WAITS: [u64; 4] = [10, 20, 40, 60];
/// How soon after it failed for lack of network a `List` tries it again.
const AGAIN: Duration = Duration::from_secs(60);
/// Why a pull was ended by us for lack of bytes: words that `reason` knows.
const DROPPED: &str = "no network: nothing was received, and the pull was dropped";
/// How often how far it is, is written down.
const EVERY: Duration = Duration::from_millis(500);
/// The longest line of an answer, and the most of a refusal.
const LINE: u64 = 64 << 10;
/// The most header lines, layers, and letters of a layer's id.
const HEADERS: usize = 64;
const LAYERS: usize = 512;
const ID: usize = 128;

/// One entry of the list, as `Images` gives it.
#[derive(serde::Serialize, Debug, PartialEq)]
pub struct Image {
    /// Short and lasting.
    pub id: String,
    /// What a person reads, with its version.
    pub name: String,
    /// The full name; a record keeps it.
    pub image: String,
    pub default: bool,
}

/// An image that was offered once: what environments made from it are called by.
#[derive(serde::Serialize, Debug, PartialEq)]
pub struct Past {
    pub name: String,
    pub image: String,
}

fn is_image(name: &str) -> bool {
    let plain = !name.starts_with('-') && !name.chars().any(|c| c.is_control() || c.is_whitespace());
    // With its registry: a short name would be looked for wherever Podman likes.
    let registry = name.split_once('/').map(|(registry, _)| registry);
    plain && registry.is_some_and(|r| r == "localhost" || r.contains(['.', ':']))
}

fn is_name(name: &str) -> bool {
    name == name.trim() && !name.is_empty() && name.chars().count() <= 64 && !name.chars().any(char::is_control)
}

/// The list in the file's text, and the images of before. Strict: anything that
/// is not as said above is an error, and so is a list without exactly one default.
fn listed(text: &str) -> Res<(Vec<Image>, Vec<Past>)> {
    let mut lines = text.lines();
    if lines.next() != Some(HEADER) {
        return Err(format!("line 1 is not \"{HEADER}\""));
    }
    let (mut found, mut past, mut default): (Vec<Image>, Vec<Past>, Option<&str>) = (Vec::new(), Vec::new(), None);
    for line in lines.filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let wrong = || format!("not \"ID IMAGE NAME\", \"past IMAGE NAME\" or one \"default ID\": {line:?}");
        if let Some(id) = line.strip_prefix("default ") {
            if default.replace(id).is_some() {
                return Err("two default lines".into());
            }
            continue;
        }
        let mut words = line.splitn(3, ' ');
        let (Some(id), Some(image), Some(name)) = (words.next(), words.next(), words.next()) else {
            return Err(wrong());
        };
        if id == "past" {
            if !is_image(image) || !is_name(name) || past.iter().any(|i| i.image == image) || past.len() == IMAGES {
                return Err(wrong());
            }
            past.push(Past { name: name.into(), image: image.into() });
            continue;
        }
        let is_id = id.starts_with(|c: char| c.is_ascii_lowercase())
            && id.len() <= 32
            && id.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
            && id != "default";
        if !is_id || !is_image(image) || !is_name(name) || found.iter().any(|i| i.id == id) || found.len() == IMAGES {
            return Err(wrong());
        }
        found.push(Image { id: id.into(), name: name.into(), image: image.into(), default: false });
    }
    let chosen = found.iter_mut().find(|i| Some(i.id.as_str()) == default);
    chosen.ok_or("no default line that names an entry")?.default = true;
    if let Some(both) = past.iter().find(|p| found.iter().any(|i| i.image == p.image)) {
        return Err(format!("offered and past: {}", both.image));
    }
    Ok((found, past))
}

/// The images to choose from, in the order to show them, and those of before.
pub fn images_and_past() -> Res<(Vec<Image>, Vec<Past>)> {
    let text = std::fs::read_to_string(NAMED).map_err(|e| format!("{NAMED}: {e}"))?;
    listed(&text).map_err(|e| format!("{NAMED}: {e}"))
}

/// The images to choose from.
pub fn images() -> Res<Vec<Image>> {
    images_and_past().map(|(images, _)| images)
}

/// The full name of the entry `id`, or of the default where none is asked for.
/// `None`: there is no such entry.
pub fn of_list(list: Vec<Image>, id: Option<&str>) -> Option<String> {
    let mut list = list.into_iter();
    list.find(|i| id.map_or(i.default, |id| i.id == id)).map(|i| i.image)
}

/// The image that a new environment starts from where none is chosen.
pub fn default_image() -> Res<String> {
    of_list(images()?, None).ok_or_else(|| format!("{NAMED}: names no image"))
}

fn state_of(person: &Person, id: &str) -> PathBuf {
    person.run_of(id).with_file_name(format!("fetch-{id}"))
}

/// Written in the environment's folder once its image is there.
fn mark_of(person: &Person, id: &str) -> PathBuf {
    person.folder_of(id).join("image-ready")
}

fn wish_of(person: &Person, id: &str) -> PathBuf {
    person.folder_of(id).join("fetch-wanted")
}

/// Says that the image of a new environment is to be downloaded.
pub fn want(person: &Person, id: &str) -> Res<()> {
    write_wish(person, id, "new")
}

fn write_wish(person: &Person, id: &str, said: &str) -> Res<()> {
    let path = wish_of(person, id);
    std::fs::write(&path, said).map_err(|e| format!("{}: {e}", path.display()))
}

/// `Some(true)` where it is wanted and was never tried.
fn wish(person: &Person, id: &str) -> Option<bool> {
    std::fs::read_to_string(wish_of(person, id)).ok().map(|said| said == "new")
}

/// No download of it starts by itself any more.
pub fn unwanted(person: &Person, id: &str) -> Res<()> {
    gone(&wish_of(person, id))
}

/// As the network's service says. What cannot be told is not metered.
fn is_metered(state: &Path) -> bool {
    #[derive(serde::Deserialize)]
    struct State {
        version: u64,
        metered: Option<bool>,
    }
    let state = std::fs::read(state).ok().and_then(|b| serde_json::from_slice::<State>(&b).ok());
    state.is_some_and(|s| s.version == 1 && s.metered == Some(true))
}

/// The environments whose image is wanted and not there.
fn wanted(person: &Person) -> Vec<Record> {
    let entries = std::fs::read_dir(person.environments()).into_iter().flatten();
    entries
        .filter_map(|e| person.load(e.ok()?.file_name().to_str()?).ok())
        .filter(|r| wish(person, &r.id).is_some() && !is_ready(person, r))
        .collect()
}

pub fn is_any_wanted(person: &Person) -> bool {
    !wanted(person).is_empty()
}

/// Whether the download of `id` is wanted and one that nobody has to ask for:
/// never tried, ended for lack of network `AGAIN` or longer ago, or any at the
/// start of `serve` (`all`).
fn is_due(person: &Person, id: &str, all: bool) -> bool {
    let has_waited = || {
        read_state(person, id).is_some_and(|said| {
            let ended = Duration::from_secs(said["at"].as_u64().unwrap_or(0));
            said["state"] == "failed" && said["reason"] == "no_network" && since_boot().saturating_sub(ended) >= AGAIN
        })
    };
    wish(person, id).is_some_and(|is_new| all || is_new || has_waited())
}

/// Which of the wanted ones may start now with nobody asking. `all`: those that
/// were tried before too, which is for the start of `serve` alone.
fn due(person: &Person, all: bool, metered: bool) -> Vec<String> {
    let mut due = Vec::new();
    for record in wanted(person) {
        let id = record.id;
        if !is_due(person, &id, all) {
            continue;
        }
        if !metered {
            due.push(id);
        } else if all && let Err(e) = held_back(person, &id) {
            rouge_peer::log!("rouge-env: {e}");
        }
    }
    due
}

/// One that a start of `serve` does not try, as the line is metered: it counts
/// as new, so that a `List` on another line tries it too. What a `serve` that
/// ended left of it goes: it waits, and has not failed.
fn held_back(person: &Person, id: &str) -> Res<()> {
    let _lock = person.lock(id)?;
    // Stopped since it was looked at: it stays stopped.
    if wish(person, id).is_none() {
        return Ok(());
    }
    if let Some(said) = read_state(person, id) {
        if going(id, &said).is_some() {
            return Ok(());
        }
        if said["state"] == "fetching" {
            forget(person, id)?;
        }
    }
    want(person, id)?;
    link::changed(person);
    Ok(())
}

/// Starts the downloads that are due, as `Fetch` does. Waits for neither the
/// network nor an engine that does not run. `all`: as in `due`; without it one
/// that another holds is left for the next call, so that a `List` or a `Create`
/// waits for nobody.
pub fn by_itself(person: &Person, all: bool) {
    if dev_mode_of(person.uid) != Some(true) {
        return;
    }
    for id in due(person, all, is_metered(Path::new(NETWORK))) {
        let lock = if all { person.lock(&id).map(Some) } else { person.try_lock(&id) };
        let started = lock.and_then(|lock| {
            // Looked at again with the lock: stopped, or tried by another.
            if let Some(lock) = lock
                && is_due(person, &id, all)
            {
                fetch(person, &lock, &id)?;
            }
            Ok(())
        });
        if let Err(e) = started {
            rouge_peer::log!("rouge-env: the image of {id}: {e}");
        }
    }
}

/// A download that goes on in this process: the file's token, and the bytes.
struct Active {
    token: String,
    received: Option<u64>,
    total: Option<u64>,
    /// While the engine is asked for the image, and only then.
    heard: Option<Heard>,
    /// A pull was given up for lack of network, and no byte has come since.
    is_stalled: bool,
    /// `forget` was said: it ends when the engine does.
    is_forgotten: bool,
}

/// When the engine last said something new, and how far the layers were.
struct Heard {
    at: Instant,
    /// How long the computer had slept by then.
    asleep: Duration,
    layers: Layers,
}

impl Heard {
    fn new(layers: Layers) -> Heard {
        Heard { at: Instant::now(), asleep: asleep(), layers }
    }
}

fn clock(clock: libc::clockid_t) -> Duration {
    let mut at = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `at` is a timespec of our own for the call to write.
    unsafe { libc::clock_gettime(clock, &mut at) };
    Duration::new(at.tv_sec as u64, at.tv_nsec as u32)
}

/// Since the computer started, its sleeps among it: the same for every process,
/// and not moved by the time of day.
fn since_boot() -> Duration {
    clock(libc::CLOCK_BOOTTIME)
}

/// How long the computer has slept since it started: `CLOCK_MONOTONIC`, which
/// `Instant` reads too, does not count sleep.
fn asleep() -> Duration {
    since_boot().saturating_sub(clock(libc::CLOCK_MONOTONIC))
}

/// The sizes of the files in the folders of the engine's temporary folder, where
/// a download writes a file for each layer.
fn written(person: &Person, id: &str) -> Vec<u64> {
    let entries = |path: &Path| std::fs::read_dir(path).into_iter().flatten().flatten();
    entries(&person.folder_of(id).join("store/tmp"))
        // Neither the type nor the size follows a link.
        .filter(|folder| folder.file_type().is_ok_and(|t| t.is_dir()))
        .flat_map(|folder| entries(&folder.path()))
        .filter_map(|file| file.metadata().ok().filter(|m| m.is_file()).map(|m| m.len()))
        .collect()
}

/// How long the engine, asked now, has said nothing new, and how far the
/// layers were then. A sleep of the computer starts that anew, at the first
/// look after it. `slept`: as `asleep` says now.
fn silence_of(id: &str, slept: Duration) -> Option<(Duration, Layers)> {
    let mut running = running();
    let heard = running.get_mut(id)?.heard.as_mut()?;
    // The two clocks are not read at one moment.
    if slept > heard.asleep + Duration::from_secs(1) {
        (heard.at, heard.asleep) = (Instant::now(), slept);
    }
    Some((heard.at.elapsed(), heard.layers.clone()))
}

/// Whether the download of `id` gets nothing that it waits for. The engine says
/// nothing while it unpacks, and may not have said the last bytes of a layer
/// before: a layer whose file has its whole size is there.
fn is_quiet(person: &Person, id: &str, slept: Duration) -> bool {
    quietness(person, id, slept).0
}

/// `is_quiet`, and for one that is not yet, how long until it may be: both of
/// one reading of the time, so that it is never neither.
fn quietness(person: &Person, id: &str, slept: Duration) -> (bool, Option<Duration>) {
    if running().get(id).is_some_and(|a| a.is_stalled) {
        return (true, None);
    }
    let Some((silent, layers)) = silence_of(id, slept) else { return (false, None) };
    match QUIET.checked_sub(silent).filter(|left| !left.is_zero()) {
        Some(left) => (false, Some(left)),
        None => (layers.is_awaiting(written(person, id)), None),
    }
}

/// What to do when the engine has said nothing for as long as it was given:
/// how long to give it now, or why the pull ends. `since_byte`: since the last
/// byte, or the start.
fn unanswered(is_awaiting: bool, silent: Duration, since_byte: Duration) -> Result<Duration, &'static str> {
    if !is_awaiting {
        return if silent < SILENCE { Ok(DROP) } else { Err("the engine: it has said nothing for too long") };
    }
    let left = GIVE_UP.saturating_sub(since_byte);
    if silent >= DROP || (left.is_zero() && silent >= QUIET) {
        return Err(DROPPED);
    }
    let next = DROP.saturating_sub(silent).min(left.max(QUIET.saturating_sub(silent)));
    Ok(next.max(Duration::from_secs(1)))
}

/// Whether the line keeps a download from asking anew: one that began on a line
/// that was not metered asks for nothing on one that is. One that began on a
/// metered line was asked for there.
fn is_held(began_metered: bool, metered: bool) -> bool {
    metered && !began_metered
}

/// After how long the pull that ended with `error` is asked for anew, within
/// the same download; `None`: the download has ended. `tries`: how many were
/// waited for since the last byte.
fn again_in(error: &str, has_received: bool, since_byte: Duration, tries: usize) -> Option<Duration> {
    let left = GIVE_UP.saturating_sub(since_byte);
    let is_dropped = error == DROPPED;
    if left.is_zero() || (!is_dropped && (!has_received || reason(error) != "no_network")) {
        return None;
    }
    let wait = if is_dropped { Duration::ZERO } else { Duration::from_secs(WAITS[tries.min(WAITS.len() - 1)]) };
    Some(wait.min(left))
}

/// Waits between two tries of a download, and wakes for nothing but a change of
/// what ends one. `Ok(false)`: stopped or removed. `Err`: dev mode went off.
fn wait_out(person: &Person, id: &str, token: &str, wait: Duration) -> Res<bool> {
    let mut watch = life::Watch::new(person)?;
    let state = state_of(person, id);
    if let Some(folder) = state.parent() {
        watch.also(folder, libc::IN_DELETE | libc::IN_MOVED_TO)?;
    }
    let end = Instant::now() + wait;
    loop {
        if dev_mode_of(person.uid) == Some(false) {
            return Err("development mode went off".into());
        }
        if !is_wanted(person, id, token) {
            return Ok(false);
        }
        if Instant::now() >= end {
            return Ok(true);
        }
        watch.until(end)?;
    }
}

/// Whether the network's service says that the line is metered.
pub fn is_line_metered() -> bool {
    is_metered(Path::new(NETWORK))
}

/// What `List` says of the downloads of this process, in texts to compare.
pub fn downloads(person: &Person) -> Downloads {
    let ids: Vec<String> = running().keys().cloned().collect();
    let mut found = Downloads::default();
    for id in ids {
        let (is_silent, left) = quietness(person, &id, asleep());
        let running = running();
        // One that was stopped or held back is nobody's download any more.
        let Some(active) = running.get(&id).filter(|a| !a.is_forgotten) else { continue };
        // With the token: a second try is told apart from the first.
        let token = &active.token;
        found.bytes.push_str(&format!("{id} {token} {:?} {:?};", active.received, active.total));
        if is_silent {
            found.silent.push_str(&format!("{id} {token};"));
            continue;
        }
        if let Some(left) = left {
            found.next = Some(found.next.map_or(left, |n| n.min(left)));
        }
    }
    found
}

/// By environment.
static RUNNING: Mutex<BTreeMap<String, Active>> = Mutex::new(BTreeMap::new());

fn running() -> MutexGuard<'static, BTreeMap<String, Active>> {
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Takes the download with this token out of memory: a later one stays.
fn over(id: &str, token: &str) {
    let mut running = running();
    if running.get(id).is_some_and(|a| a.token == token) {
        running.remove(id);
    }
    drop(running);
    watch::moved();
}

/// What the file says of a download that goes on here, if it is this one.
fn going(id: &str, said: &Value) -> Option<Value> {
    let running = running();
    let active = running.get(id).filter(|a| said["token"] == a.token.as_str())?;
    let mut state = json!({"state": "fetching"});
    // Left out where not known, never null.
    for (name, bytes) in [("received", active.received), ("total", active.total)] {
        if let Some(bytes) = bytes {
            state[name] = bytes.into();
        }
    }
    Some(state)
}

fn read_state(person: &Person, id: &str) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(state_of(person, id)).ok()?).ok()
}

fn write_state(person: &Person, id: &str, state: &Value) -> Res<()> {
    let path = state_of(person, id);
    let new = path.with_extension("new");
    std::fs::write(&new, state.to_string())
        .and_then(|()| std::fs::rename(&new, &path))
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn gone(path: &Path) -> Res<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", path.display())),
        _ => Ok(()),
    }
}

/// That the image of this record is in the store.
pub fn is_ready(person: &Person, record: &Record) -> bool {
    std::fs::read_to_string(mark_of(person, &record.id)).is_ok_and(|name| name == record.image)
}

pub fn ready(person: &Person, record: &Record) -> Res<()> {
    unwanted(person, &record.id)?;
    if is_ready(person, record) {
        return Ok(());
    }
    let path = mark_of(person, &record.id);
    std::fs::write(&path, &record.image).map_err(|e| format!("{}: {e}", path.display()))?;
    link::changed(person);
    Ok(())
}

/// Takes the mark away: the image is not, or will not be, there.
pub fn unready(person: &Person, id: &str) -> Res<()> {
    gone(&mark_of(person, id))
}

/// Whether this process downloads the image of `record` now, through a running
/// engine. Over once the image is said to be there.
pub fn is_pulling(person: &Person, record: &Record) -> bool {
    running().contains_key(&record.id) && !is_ready(person, record)
}

/// `setup` of `List`. Starts nothing and waits for nothing.
pub fn setup(person: &Person, record: &Record) -> Value {
    setup_on(person, record, Path::new(NETWORK))
}

fn setup_on(person: &Person, record: &Record, network: &Path) -> Value {
    let id = &record.id;
    // Asked each time, so that it goes with the connection.
    let waiting = || {
        if wish(person, id).is_some() && is_metered(network) {
            json!({"state": "waiting", "reason": "metered"})
        } else {
            json!({"state": "waiting"})
        }
    };
    let looked = || {
        if is_ready(person, record) {
            return Ok(json!({"state": "ready"}));
        }
        let Some(mut said) = read_state(person, id) else {
            return Ok(waiting());
        };
        if said["state"] == "fetching" {
            let mut state = going(id, &said).ok_or(())?;
            if is_quiet(person, id, asleep()) {
                state["reason"] = "no_network".into();
            }
            return Ok(state);
        }
        // Still wanted, and a metered line is not tried by itself (`due`): it
        // waits for another line.
        if said["state"] == "failed" && said["reason"] == "no_network" && wish(person, id).is_some() && is_metered(network) {
            return Ok(waiting());
        }
        if let Some(said) = said.as_object_mut() {
            said.remove("token");
            said.remove("at");
        }
        Ok(said)
    };
    // Looked at twice: it may have ended between the file and the memory.
    // Still "fetching" with nobody at it: whoever downloaded has gone. One that
    // is still wanted is taken up again.
    looked().or_else(|()| looked()).unwrap_or_else(|()| match wish(person, id) {
        Some(_) => waiting(),
        None => json!({"state": "failed", "reason": "broken"}),
    })
}

/// Ends what is said of a download, so that the one who makes it writes no
/// more. With the environment's lock; the engine's end then ends the download.
pub fn forget(person: &Person, id: &str) -> Res<()> {
    gone(&state_of(person, id))?;
    if let Some(active) = running().get_mut(id) {
        active.is_forgotten = true;
    }
    watch::moved();
    Ok(())
}

/// What came of asking for the image.
#[derive(Debug, PartialEq)]
pub enum Fetch {
    Ready,
    Started,
    Going,
}

/// Whether a newer build of the image of this name could be had: it names a
/// registry, and not this computer.
pub fn has_registry(name: &str) -> bool {
    is_image(name) && !name.starts_with("localhost/")
}

/// One pull of the newest build of the record's image, through its running
/// engine, for a rebuild. `tell` hears the bytes so far and of all, and whether
/// the network is awaited, once a second at least, and says whether to go on.
pub fn newest(person: &Person, record: &Record, mut tell: impl FnMut(Option<u64>, Option<u64>, bool) -> bool) -> Res<()> {
    const LOOK: Duration = Duration::from_secs(1);
    may_ask(person)?;
    let layers = std::cell::RefCell::new((Layers::default(), Instant::now(), Instant::now()));
    let tell = std::cell::RefCell::new(&mut tell);
    let say = |is_quiet| {
        let (received, total) = layers.borrow().0.sum();
        (tell.borrow_mut())(received, total, is_quiet)
    };
    pull(
        &person.socket_of(&record.id),
        &record.image,
        LOOK,
        |now, news| {
            if news != News::Nothing {
                let mut layers = layers.borrow_mut();
                (layers.0, layers.1) = (now.clone(), Instant::now());
                if news == News::Bytes {
                    layers.2 = Instant::now();
                }
            }
            say(false)
        },
        || {
            let (is_awaiting, silent, since_byte) = {
                let layers = layers.borrow();
                (layers.0.is_awaiting(written(person, &record.id)), layers.1.elapsed(), layers.2.elapsed())
            };
            if !say(is_awaiting && silent >= QUIET) {
                return Err("stopped".into());
            }
            Ok(unanswered(is_awaiting, silent, since_byte)?.min(LOOK))
        },
    )
}

/// The one place that decides whether the image of `id` has to be downloaded
/// and starts it, in a thread of this process, for `Fetch` and `NewSession`
/// alike. `_lock`: the environment's, held. A running engine's word counts
/// before the mark.
pub fn fetch(person: &Person, _lock: &File, id: &str) -> Res<Fetch> {
    let record = person.load(id)?;
    if state(person, id)? == "running" {
        if !needs_image(person, &record)? {
            ready(person, &record)?;
            return Ok(Fetch::Ready);
        }
        unready(person, id)?;
    } else if is_ready(person, &record) {
        return Ok(Fetch::Ready);
    }
    if read_state(person, id).is_some_and(|s| s["state"] == "fetching" && going(id, &s).is_some()) {
        return Ok(Fetch::Going);
    }
    // Tried from here on, and taken up again if this `serve` ends first.
    write_wish(person, id, "tried")?;
    let token = new_id()?;
    // In memory before the file says it: who reads the file finds it.
    running().insert(id.to_owned(), Active { token: token.clone(), received: None, total: None, heard: None, is_stalled: false, is_forgotten: false });
    let own = Person { uid: person.uid, home: person.home.clone(), runtime: person.runtime.clone() };
    let spawned = write_state(person, id, &json!({"token": token, "state": "fetching"})).and_then(|()| {
        let (id, token) = (id.to_owned(), token.clone());
        std::thread::Builder::new()
            .spawn(move || {
                let done = download(&own, &record, &token);
                finish(&own, &id, &token, done);
            })
            .map_err(|e| format!("a thread: {e}"))
    });
    if let Err(e) = spawned {
        over(id, &token);
        forget(person, id)?;
        return Err(e);
    }
    link::changed(person);
    Ok(Fetch::Started)
}

/// Whether the download is still the one that is wanted. With the
/// environment's lock, so that `Stop` and `Remove` are not written over.
fn is_wanted(person: &Person, id: &str, token: &str) -> bool {
    read_state(person, id).is_some_and(|s| s["token"] == token)
}

/// Text of the engine's, fit for the log: its end, and no control characters.
pub fn short(said: &str) -> String {
    let plain: Vec<char> = said.chars().filter(|c| !c.is_control()).collect();
    plain[plain.len().saturating_sub(300)..].iter().collect()
}

/// Writes down how the download ended, under the environment's lock.
fn finish(person: &Person, id: &str, token: &str, done: Res<()>) {
    // Only a lack of network is tried again by itself.
    let mut is_wanted_still = false;
    let failed = match &done {
        Ok(()) => None,
        // Dev mode going off ended the engine: nothing failed. Not known is
        // not off.
        Err(_) if dev_mode_of(person.uid) == Some(false) => None,
        Err(e) => {
            rouge_peer::log!("rouge-env: the image of {id} is not downloaded: {}", short(e));
            let reason = reason(e);
            is_wanted_still = reason == "no_network";
            let mut said = json!({"token": token, "state": "failed", "reason": reason});
            if is_wanted_still {
                said["at"] = since_boot().as_secs().into();
            }
            Some(said)
        }
    };
    // A record that was removed has no lock, and nothing to write.
    let lock = person.lock(id).ok();
    let wanted = lock.is_some() && is_wanted(person, id, token);
    if wanted {
        let written = match &failed {
            Some(state) => write_state(person, id, state),
            None => gone(&state_of(person, id)),
        };
        // What is left says "fetching" with nobody at it, which reads as failed
        // or waiting.
        if let Err(e) = written {
            rouge_peer::log!("rouge-env: {e}");
        }
        if !is_wanted_still && let Err(e) = unwanted(person, id) {
            rouge_peer::log!("rouge-env: {e}");
        }
    }
    over(id, token);
    drop(lock);
    if wanted {
        link::changed(person);
    }
}

/// Whether the engine's socket may still be connected to: with dev mode off,
/// that would start the engine again.
fn may_ask(person: &Person) -> Res<()> {
    match dev_mode_of(person.uid) {
        Some(true) => Ok(()),
        _ => Err("development mode is not on".into()),
    }
}

fn download(person: &Person, record: &Record, token: &str) -> Res<()> {
    let id = &record.id;
    let began_metered = is_metered(Path::new(NETWORK));
    {
        let _lock = person.lock(id)?;
        // Stopped or removed since it was asked for: no engine.
        if !is_wanted(person, id, token) {
            return Ok(());
        }
        start(person, record)?;
    }
    may_ask(person)?;
    // Looked at again before each connection to the engine's socket: after a
    // `Stop` none is made.
    let wanted = || -> Res<bool> {
        let _lock = person.lock(id)?;
        Ok(is_wanted(person, id, token))
    };
    if !wanted()? {
        return Ok(());
    }
    let mut last = None::<Instant>;
    let last_byte = Cell::new(Instant::now());
    let (has_received, tries) = (Cell::new(false), Cell::new(0));
    let mut is_again = false;
    // Not for one that was stopped: a look would start its engine.
    while wanted()? && needs_image(person, record)? {
        {
            let _lock = person.lock(id)?;
            if !is_wanted(person, id, token) {
                return Ok(());
            }
            // The engine may have ended while nothing asked it.
            if is_again {
                start(person, record)?;
            }
        }
        let heard = |heard: Option<Heard>, news: Option<(&Layers, News)>| {
            if let Some(active) = running().get_mut(id.as_str()).filter(|a| a.token == token) {
                if let Some((layers, news)) = news {
                    active.is_stalled &= news != News::Bytes;
                    // Until bytes come again, how far it was stays said.
                    if !active.is_stalled {
                        (active.received, active.total) = layers.sum();
                    }
                }
                active.heard = heard;
            }
            watch::moved();
        };
        // The wait for the registry's first answer counts too.
        heard(Some(Heard::new(Layers::default())), None);
        let first = GIVE_UP.saturating_sub(last_byte.get().elapsed()).clamp(QUIET, DROP);
        let pulled = pull(
            &person.socket_of(id),
            &record.image,
            first,
            |layers, news| {
                if news == News::Bytes {
                    last_byte.set(Instant::now());
                    has_received.set(true);
                    tries.set(0);
                }
                if news != News::Nothing {
                    heard(Some(Heard::new(layers.clone())), Some((layers, news)));
                }
                if last.is_some_and(|at| at.elapsed() < EVERY) {
                    return true;
                }
                last = Some(Instant::now());
                // Not known goes on, as a running engine does (life.rs).
                dev_mode_of(person.uid) != Some(false) && is_wanted(person, id, token)
            },
            || {
                let (silent, layers) = silence_of(id, asleep()).unwrap_or_default();
                let is_awaiting = layers.is_awaiting(written(person, id));
                Ok(unanswered(is_awaiting, silent, last_byte.get().elapsed())?)
            },
        );
        heard(None, None);
        may_ask(person)?;
        if !is_wanted(person, id, token) {
            return Ok(());
        }
        // The engine's word, whatever the stream said: a cut one says nothing,
        // and an image may be there after an error at the end.
        if !needs_image(person, record)? {
            break;
        }
        let error = pulled.err().unwrap_or_else(|| "unexpected EOF: the download ended with no image".into());
        let Some(wait) = again_in(&error, has_received.get(), last_byte.get().elapsed(), tries.get()) else {
            return Err(error);
        };
        rouge_peer::log!("rouge-env: the image of {id} is asked for again in {} s: {}", wait.as_secs(), short(&error));
        if let Some(active) = running().get_mut(id.as_str()).filter(|a| a.token == token) {
            active.is_stalled = true;
        }
        watch::moved();
        if error != DROPPED {
            tries.set(tries.get() + 1);
            if !wait_out(person, id, token, wait)? {
                return Ok(());
            }
        }
        may_ask(person)?;
        // Ended as it stands, for lack of network: it stays wanted, and a
        // `List` on another line tries it.
        if is_held(began_metered, is_metered(Path::new(NETWORK))) {
            return Err(error);
        }
        is_again = true;
    }
    let _lock = person.lock(id)?;
    // Not for a record that was removed, or a download that was stopped.
    if is_wanted(person, id, token) {
        ready(person, record)?;
    }
    Ok(())
}

/// What the person can do something about, from the engine's words.
pub fn reason(said: &str) -> &'static str {
    let said = said.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| said.contains(w));
    if has(&["no space left on device", "disk quota exceeded"]) {
        "disk_full"
    } else if has(&[
        "no network",
        "dial tcp",
        "dial udp",
        "no such host",
        "connection refused",
        "network is unreachable",
        "no route to host",
        "i/o timeout",
        "tls handshake timeout",
        "server misbehaving",
        "temporary failure in name resolution",
    ]) {
        // Before the words of a layer: a network that goes is named in them.
        "no_network"
    } else if has(&["unexpected eof", "writing blob", "digest did not match", "does not match", "connection reset"]) {
        "broken"
    } else if has(&["manifest unknown", "name unknown", "repository not found"]) {
        "not_found"
    } else {
        "failed"
    }
}

/// What a line of the engine's answer says that was not said before.
#[derive(Clone, Copy, PartialEq, Debug)]
enum News {
    Nothing,
    Other,
    /// Bytes of a layer arrived.
    Bytes,
}

/// How far the layers are: each one's bytes by its id.
#[derive(Default, Clone)]
struct Layers {
    bytes: HashMap<String, (u64, u64)>,
    /// Those that were announced, with no size said yet.
    unsized_: HashSet<String>,
    /// Whether any layer was named: before that the registry is asked.
    is_named: bool,
}

impl Layers {
    /// Takes one line of the engine's answer. `Err`: what it says went wrong.
    fn heard(&mut self, line: &[u8]) -> Res<News> {
        let Ok(said) = serde_json::from_slice::<Value>(line) else {
            return Ok(News::Nothing);
        };
        let error = said["error"].as_str().or_else(|| said["errorDetail"]["message"].as_str());
        if let Some(error) = error {
            return Err(error.to_owned());
        }
        let Some(id) = said.get("id").and_then(Value::as_str) else {
            return Ok(News::Nothing);
        };
        let is_known = self.bytes.contains_key(id) || self.unsized_.contains(id);
        if id.len() > ID || (self.bytes.len() + self.unsized_.len() >= LAYERS && !is_known) {
            return Err("the engine names more layers than an image has".into());
        }
        let number = |name| said["progressDetail"][name].as_u64();
        let news = if let (Some(current), Some(total)) = (number("current"), number("total")) {
            self.unsized_.remove(id);
            let now = (current.min(total), total);
            match self.bytes.insert(id.to_owned(), now) {
                Some(before) if before == now => News::Nothing,
                Some((before, _)) if now.0 <= before => News::Other,
                None if now.0 == 0 => News::Other,
                _ => News::Bytes,
            }
        } else if said["status"] == "Download complete" {
            let was_unsized = self.unsized_.remove(id);
            let grew = self.bytes.get_mut(id).is_some_and(|layer| std::mem::replace(&mut layer.0, layer.1) != layer.1);
            if was_unsized || grew { News::Bytes } else { News::Nothing }
        } else if said["status"] == "Pulling fs layer" && !self.bytes.contains_key(id) && self.unsized_.insert(id.to_owned()) {
            News::Other
        } else {
            News::Nothing
        };
        self.is_named |= said["status"] == "Pulling fs layer" || !self.bytes.is_empty();
        Ok(news)
    }

    /// Whether more bytes, or a first answer, are still to come. `written`: the
    /// sizes of the files that the download has written.
    fn is_awaiting(&self, mut written: Vec<u64>) -> bool {
        if !self.is_named || !self.unsized_.is_empty() {
            return true;
        }
        // Each file stands for one layer: the finished ones take theirs first.
        let mut has_file = |total: u64| written.iter().position(|&size| size == total).map(|i| written.swap_remove(i)).is_some();
        for &(current, total) in self.bytes.values() {
            if current == total {
                has_file(total);
            }
        }
        self.bytes.values().any(|&(current, total)| current < total && !has_file(total))
    }

    /// The bytes so far and of the layers known, within what Varlink's `int`
    /// holds.
    fn sum(&self) -> (Option<u64>, Option<u64>) {
        let sum = |pick: fn(&(u64, u64)) -> u64| {
            let all = self.bytes.values().map(pick).fold(0, u64::saturating_add);
            (!self.bytes.is_empty()).then(|| all.min(i64::MAX as u64))
        };
        (sum(|l| l.0), sum(|l| l.1))
    }
}

fn encoded(name: &str) -> String {
    name.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'_' | b'-' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Pulls `image` through the engine at `socket`. `tell` hears how far the
/// layers are and what is new, and says whether to go on. `silent` is asked
/// when the engine has said nothing for `first`, and then for what it says; an
/// error of it ends the pull, and so does the end of the connection, which the
/// engine takes as the end of its own. HTTP/1.0: the answer is not cut in pieces
/// and ends with the connection.
fn pull(
    socket: &Path,
    image: &str,
    first: Duration,
    mut tell: impl FnMut(&Layers, News) -> bool,
    mut silent: impl FnMut() -> Res<Duration>,
) -> Res<()> {
    let failed = |e: std::io::Error| format!("the engine: {e}");
    let mut engine = UnixStream::connect(socket).map_err(failed)?;
    engine.set_read_timeout(Some(first)).map_err(failed)?;
    let waits = engine.try_clone().map_err(failed)?;
    engine.set_write_timeout(Some(SILENCE)).map_err(failed)?;
    write!(
        engine,
        "POST /v1.41/images/create?fromImage={} HTTP/1.0\r\nHost: engine\r\nContent-Length: 0\r\n\r\n",
        encoded(image)
    )
    .map_err(failed)?;
    answer(BufReader::new(engine), &mut tell, &mut || waits.set_read_timeout(Some(silent()?)).map_err(failed))
}

/// A line of at most `LINE` bytes into `line`; 0 at the end. A longer one is an
/// error, not two halves. `silent`: the socket's time for a read is over; what
/// was read of the line stays.
fn line_of(from: &mut impl BufRead, line: &mut Vec<u8>, silent: &mut dyn FnMut() -> Res<()>) -> Res<usize> {
    use std::io::ErrorKind::{TimedOut, WouldBlock};
    line.clear();
    loop {
        match (&mut *from).take(LINE - line.len() as u64).read_until(b'\n', line) {
            Ok(_) => break,
            Err(e) if matches!(e.kind(), WouldBlock | TimedOut) => silent()?,
            Err(e) => return Err(format!("the engine: {e}")),
        }
    }
    if line.len() as u64 == LINE && !line.ends_with(b"\n") {
        return Err("the engine's answer has a line with no end".into());
    }
    Ok(line.len())
}

fn answer(
    mut from: impl BufRead,
    tell: &mut impl FnMut(&Layers, News) -> bool,
    silent: &mut dyn FnMut() -> Res<()>,
) -> Res<()> {
    let mut line = Vec::new();
    line_of(&mut from, &mut line, silent)?;
    let taken = line.split(|&b| b == b' ').nth(1) == Some(b"200");
    let mut headers = 0;
    while line_of(&mut from, &mut line, silent)? > 0 && !matches!(line.as_slice(), b"\r\n" | b"\n") {
        headers += 1;
        if headers > HEADERS {
            return Err("the engine's answer has too many header lines".into());
        }
    }
    if !taken {
        let mut body = Vec::new();
        from.take(LINE).read_to_end(&mut body).map_err(|e| format!("the engine: {e}"))?;
        let said: Value = serde_json::from_slice(&body).unwrap_or_default();
        let said = said["message"].as_str().map_or_else(|| String::from_utf8_lossy(&body), Into::into);
        return Err(format!("the engine refused: {}", short(&said)));
    }
    let mut layers = Layers::default();
    while line_of(&mut from, &mut line, silent)? > 0 {
        let news = layers.heard(&line)?;
        if !tell(&layers, news) {
            return Err("stopped".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_has_ids_names_and_exactly_one_default() {
        let both = |text: &str| listed(&format!("{HEADER}\n{text}"));
        let of = |text: &str| both(text).map(|(images, _)| images);
        let two = "# why\ndebian quay.io/a/d:1 Debian 1\nfedora 127.0.0.1:5000/f Fedora\n";
        let list = of(&format!("{two}default fedora\n")).unwrap();
        assert_eq!(list.iter().map(|i| (&*i.id, &*i.name, i.default)).collect::<Vec<_>>(),
                   [("debian", "Debian 1", false), ("fedora", "Fedora", true)]);
        assert_eq!(of_list(list, None).as_deref(), Some("127.0.0.1:5000/f"));
        // An image of any registry, one of our own later too, and by digest.
        let pinned = format!("ghcr.io/o/n@sha256:{}", "a".repeat(64));
        let list = of(&format!("own {pinned} Own 1\ndefault own\n")).unwrap();
        assert_eq!(of_list(list, None), Some(pinned));
        let chosen = |id| of_list(of(&format!("{two}default fedora\n")).unwrap(), id);
        assert_eq!(chosen(Some("debian")).as_deref(), Some("quay.io/a/d:1"));
        assert_eq!(chosen(Some("ubuntu")), None);
        assert_eq!(chosen(Some("")), None);
        // One of before has a name, and is not among those to choose from.
        let (list, past) = both("d a.io/new:1 D 1\npast a.io/old:1 D 1\npast b.io/old E 2\ndefault d\n").unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(past.iter().map(|p| (&*p.image, &*p.name)).collect::<Vec<_>>(), [("a.io/old:1", "D 1"), ("b.io/old", "E 2")]);
        assert_eq!(of_list(list, Some("past")), None);
        for bad in [
            "".into(),
            "default debian\n".into(),
            two.to_owned(),
            format!("{two}default debian\ndefault debian\n"),
            format!("{two}default debian\ndefault fedora\n"),
            format!("{two}default ubuntu\n"),
            format!("{two}debian a.io/x Again\ndefault debian\n"),
            "d debian:1 Short\ndefault d\n".into(),
            "d library/debian No registry\ndefault d\n".into(),
            "d -x.io/a Option\ndefault d\n".into(),
            "d a.io/x\ndefault d\n".into(),
            "d a.io/x  Two spaces\ndefault d\n".into(),
            "d a.io/x Bell\u{7}\ndefault d\n".into(),
            "D a.io/x Upper\ndefault D\n".into(),
            "default a.io/x Reserved\n".into(),
            "past a.io/x Reserved\ndefault past\n".into(),
            "d a.io/x N\npast a.io/x Offered too\ndefault d\n".into(),
            "d a.io/x N\npast a.io/y Y\npast a.io/y Twice\ndefault d\n".into(),
            "d a.io/x N\npast a.io/y\ndefault d\n".into(),
            "d a.io/x N\npast library/y No registry\ndefault d\n".into(),
            (0..=IMAGES).map(|i| format!("i{i} a.io/x N\n")).collect::<String>() + "default i0\n",
        ] {
            assert!(of(&bad).is_err(), "{bad:?}");
        }
        // A file of before has one name and no list: not read.
        assert!(listed("rouge-environment-image 1\nquay.io/a/b:1\n").is_err());
        assert!(listed("d a.io/x N\ndefault d\n").is_err(), "no header");
        // The file that goes into the image.
        assert!(listed(include_str!("../../image")).is_ok());
    }

    #[test]
    fn the_engine_says_how_far_each_layer_is_and_what_went_wrong() {
        let mut layers = Layers::default();
        let mut heard = |line: &str| layers.heard(line.as_bytes()).map(|_| layers.sum());
        assert_eq!(heard(r#"{"status":"Pulling fs layer","progressDetail":{},"id":"a"}"#), Ok((None, None)));
        heard(r#"{"status":"Downloading","progressDetail":{"current":1,"total":10},"id":"a"}"#).unwrap();
        let two = heard(r#"{"status":"Downloading","progressDetail":{"current":5,"total":20},"id":"b"}"#);
        assert_eq!(two, Ok((Some(6), Some(30))));
        assert_eq!(heard(r#"{"status":"Download complete","progressDetail":{},"id":"a"}"#), Ok((Some(15), Some(30))));
        assert_eq!(heard(r#"{"error":"no","errorDetail":{}}"#), Err("no".into()));
        assert_eq!(heard(r#"{"errorDetail":{"message":"only here"}}"#), Err("only here".into()));
    }

    #[test]
    fn a_reason_is_one_the_person_can_act_on() {
        for (said, want) in [
            ("writing blob: unpacking failed: write /f1: no space left on device", "disk_full"),
            ("writing blob: storing blob to file: happened during read: unexpected EOF", "broken"),
            ("pinging container registry x: Get \"https://x/v2/\": dial tcp 1.2.3.4:5: connect: connection refused", "no_network"),
            ("lookup nohost.invalid: no such host", "no_network"),
            ("writing blob: happened during read: dial tcp 1.2.3.4:5: i/o timeout", "no_network"),
            ("the engine did not start: no network of yours ()", "no_network"),
            ("reading manifest 1 in x/y: manifest unknown", "not_found"),
            ("reading manifest 1 in x/y: received unexpected HTTP status: 500", "failed"),
            ("/a/b: No space left on device (os error 28)", "disk_full"),
            ("something else", "failed"),
        ] {
            assert_eq!(reason(said), want, "{said}");
        }
    }

    #[test]
    fn an_answer_has_its_limits() {
        let said = |text: &str| answer(text.as_bytes(), &mut |_, _| true, &mut || Ok(()));
        let ok = |body: &str| said(&format!("HTTP/1.0 200 OK\r\nA: b\r\n\r\n{body}"));
        assert_eq!(ok("{}\n"), Ok(()));
        let long = format!("{{\"error\":\"{}\"}}\n", "x".repeat(LINE as usize));
        assert!(ok(&long).unwrap_err().contains("no end"));
        assert!(said(&format!("HTTP/1.0 200 OK\n{}\n", "A: b\n".repeat(HEADERS + 1))).unwrap_err().contains("header"));
        let most = u64::MAX;
        let layer = |i: usize| format!("{{\"id\":\"{i}\",\"progressDetail\":{{\"current\":{most},\"total\":{most}}}}}\n");
        let many: String = (0..=LAYERS).map(layer).collect();
        assert!(ok(&many).unwrap_err().contains("layers"));
        let mut sums = Vec::new();
        answer(format!("HTTP/1.0 200 OK\n\n{}{}", layer(1), layer(2)).as_bytes(), &mut |layers, _| {
            sums.push(layers.sum());
            true
        }, &mut || Ok(()))
        .unwrap();
        assert_eq!(sums.last(), Some(&(Some(i64::MAX as u64), Some(i64::MAX as u64))));
        let refused = said("HTTP/1.0 500 X\r\n\r\nplain\n\u{1b}[31mtext").unwrap_err();
        assert_eq!(refused, "the engine refused: plain[31mtext");
    }

    /// A person with a record in a scratch folder.
    fn someone() -> (PathBuf, Person, Record) {
        let top = std::env::temp_dir().join(format!("rouge-env-fetch-{}", new_id().unwrap()));
        let person = Person { uid: 0, home: top.join("home"), runtime: top.join("run") };
        let record = Record { id: new_id().unwrap(), name: "n".into(), image: "a.io/b".into(), folders: Vec::new(), home: crate::record::root_home(), color: String::new() };
        std::fs::create_dir_all(person.folder_of(&record.id)).unwrap();
        std::fs::create_dir_all(person.run_of(&record.id).parent().unwrap()).unwrap();
        (top, person, record)
    }

    /// A download as `fetch` registers one.
    fn registered(person: &Person, id: &str, token: &str, total: Option<u64>) {
        running().insert(id.to_owned(), Active { token: token.into(), received: None, total, heard: None, is_stalled: false, is_forgotten: false });
        write_state(person, id, &json!({"token": token, "state": "fetching"})).unwrap();
    }

    #[test]
    fn a_download_that_receives_nothing_is_said_to_await_the_network() {
        let (top, person, record) = someone();
        let id = record.id.clone();
        registered(&person, &id, "t", None);
        let folder = person.folder_of(&id).join("store/tmp/container_images_storage1");
        std::fs::create_dir_all(&folder).unwrap();
        let file = |name: &str, bytes: usize| std::fs::write(folder.join(name), vec![0; bytes]).unwrap();
        let reason = || setup(&person, &record).get("reason").cloned();
        let mut layers = Layers::default();
        // As `download` does: only what is news starts the wait anew.
        let mut heard = |line: &str| {
            let is_news = layers.heard(line.as_bytes()).unwrap() != News::Nothing;
            if is_news {
                running().get_mut(&id).unwrap().heard = Some(Heard::new(layers.clone()));
            }
            is_news
        };
        let long_ago = || {
            let mut running = running();
            let heard = running.get_mut(&id).unwrap().heard.as_mut().unwrap();
            heard.at = Instant::now().checked_sub(QUIET).unwrap();
        };
        let at = |layer: &str, current: u64| {
            format!(r#"{{"status":"Downloading","progressDetail":{{"current":{current},"total":10}},"id":"{layer}"}}"#)
        };
        let named = |status: &str, layer: &str| format!(r#"{{"status":"{status}","progressDetail":{{}},"id":"{layer}"}}"#);
        // The engine is not asked yet.
        assert_eq!(reason(), None);
        // The registry: said only once it has answered nothing for long.
        running().get_mut(&id).unwrap().heard = Some(Heard::new(Layers::default()));
        assert_eq!(reason(), None);
        long_ago();
        assert_eq!(setup(&person, &record), json!({"state": "fetching", "reason": "no_network"}));
        // A layer is announced, then bytes of it come, then none.
        assert!(heard(&named("Pulling fs layer", "a")));
        assert_eq!(reason(), None);
        long_ago();
        assert_eq!(reason(), Some("no_network".into()));
        assert!(heard(&at("a", 4)));
        assert_eq!(reason(), None);
        file("1", 4);
        long_ago();
        assert!(!heard(&at("a", 4)), "the same again is not news");
        assert_eq!(reason(), Some("no_network".into()));
        // They come again.
        assert!(heard(&at("a", 9)));
        assert_eq!(reason(), None);
        // All are there, the last of them not said: the engine unpacks.
        file("1", 10);
        long_ago();
        assert_eq!(reason(), None);
        // One file is one layer's: a second of the same size is still awaited.
        heard(&at("b", 2));
        long_ago();
        assert_eq!(reason(), Some("no_network".into()));
        file("2", 10);
        assert_eq!(reason(), None);
        // Said to be complete, and no file is left: nothing to come.
        heard(&named("Download complete", "a"));
        heard(&named("Download complete", "b"));
        std::fs::remove_dir_all(&folder).unwrap();
        long_ago();
        assert_eq!(reason(), None);
        over(&id, "t");
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn a_pull_with_nothing_to_come_for_two_minutes_is_dropped_and_not_while_it_unpacks() {
        let secs = Duration::from_secs;
        // Awaited: given what is left of `DROP`, then dropped.
        assert_eq!(unanswered(true, secs(15), secs(15)), Ok(DROP - secs(15)));
        assert_eq!(unanswered(true, DROP, DROP), Err(DROPPED));
        // `GIVE_UP` after the last byte ends it sooner.
        assert_eq!(unanswered(true, secs(20), GIVE_UP - secs(40)), Ok(secs(40)));
        assert_eq!(unanswered(true, secs(60), GIVE_UP), Err(DROPPED));
        assert_eq!(unanswered(true, secs(1), GIVE_UP), Ok(QUIET - secs(1)));
        // Unpacking: never dropped, and ends as it did before.
        assert_eq!(unanswered(false, DROP, GIVE_UP * 2), Ok(DROP));
        let error = unanswered(false, SILENCE, SILENCE).unwrap_err();
        assert_eq!((reason(error), reason(DROPPED)), ("failed", "no_network"));
    }

    #[test]
    fn a_download_that_lost_the_network_is_asked_for_again_until_ten_minutes_are_over() {
        let secs = Duration::from_secs;
        let lost = "dial tcp 1.2.3.4:5: connect: network is unreachable";
        let waits: Vec<_> = (0..6).map(|tries| again_in(lost, true, secs(1), tries)).collect();
        assert_eq!(waits, [10, 20, 40, 60, 60, 60].map(|s| Some(secs(s))));
        assert_eq!(again_in(lost, true, GIVE_UP - secs(5), 3), Some(secs(5)));
        assert_eq!(again_in(lost, true, GIVE_UP, 3), None);
        // Nothing ever came: it fails at once. Dropped as silent, it is asked anew.
        assert_eq!(again_in(lost, false, secs(1), 0), None);
        assert_eq!(again_in(DROPPED, false, DROP, 0), Some(Duration::ZERO));
        assert_eq!(again_in(DROPPED, false, GIVE_UP, 0), None);
        // Another failure is the person's.
        assert_eq!(again_in("no space left on device", true, secs(1), 0), None);
    }

    #[test]
    fn a_download_that_began_on_an_unmetered_line_asks_nothing_anew_on_a_metered_one() {
        assert!(is_held(false, true));
        assert!(!is_held(false, false));
        // Asked for on the metered line.
        assert!(!is_held(true, true) && !is_held(true, false));
    }

    #[test]
    fn a_wait_ends_at_once_when_the_download_is_stopped() {
        let (top, person, record) = someone();
        let id = record.id.clone();
        registered(&person, &id, "t", None);
        assert_eq!(wait_out(&person, &id, "t", Duration::from_millis(20)), Ok(true));
        let gone = state_of(&person, &id);
        let stopper = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            std::fs::remove_file(gone).unwrap();
        });
        let asked = Instant::now();
        assert_eq!(wait_out(&person, &id, "t", Duration::from_secs(30)), Ok(false));
        assert!(asked.elapsed() < Duration::from_secs(10));
        stopper.join().unwrap();
        over(&id, "t");
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn one_that_failed_for_the_network_is_tried_by_a_list_a_minute_later() {
        let (top, person, record) = someone();
        person.replace(&record).unwrap();
        let id = record.id.clone();
        let failed = |reason: &str, ago: Duration| {
            let at = since_boot().saturating_sub(ago).as_secs();
            write_state(&person, &id, &json!({"token": "t", "state": "failed", "reason": reason, "at": at})).unwrap();
        };
        write_wish(&person, &id, "tried").unwrap();
        failed("no_network", Duration::from_secs(5));
        assert!(due(&person, false, false).is_empty());
        // Neither said: what the machine has run may be less than `AGAIN`.
        write_state(&person, &id, &json!({"token": "t", "state": "failed", "reason": "no_network", "at": 0})).unwrap();
        assert_eq!(due(&person, false, false).len(), usize::from(since_boot() >= AGAIN));
        assert!(due(&person, false, true).is_empty(), "metered");
        assert_eq!(setup(&person, &record), json!({"state": "failed", "reason": "no_network"}));
        failed("disk_full", Duration::from_secs(3600));
        assert!(due(&person, false, false).is_empty());
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn a_sleep_of_the_computer_starts_the_wait_anew() {
        let (top, person, record) = someone();
        let id = record.id.clone();
        registered(&person, &id, "t", None);
        let mut heard = Heard::new(Layers::default());
        heard.at = Instant::now().checked_sub(QUIET).unwrap();
        running().get_mut(&id).unwrap().heard = Some(heard);
        let slept = asleep();
        assert!(is_quiet(&person, &id, slept));
        // It slept a minute since: nothing is said for `QUIET` after that.
        let slept = slept + Duration::from_secs(60);
        assert!(!is_quiet(&person, &id, slept));
        running().get_mut(&id).unwrap().heard.as_mut().unwrap().at = Instant::now().checked_sub(QUIET).unwrap();
        assert!(is_quiet(&person, &id, slept));
        over(&id, "t");
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn a_download_is_said_to_go_on_only_while_it_is_in_memory() {
        let (top, person, record) = someone();
        assert_eq!(setup(&person, &record)["state"], "waiting");
        registered(&person, &record.id, "t", Some(3));
        // What is not known is left out, not null.
        assert_eq!(setup(&person, &record), json!({"state": "fetching", "total": 3}));
        // As after a `serve` that ended.
        over(&record.id, "t");
        assert_eq!(setup(&person, &record), json!({"state": "failed", "reason": "broken"}));
        ready(&person, &record).unwrap();
        assert_eq!(setup(&person, &record), json!({"state": "ready"}));
        // Another image is not there.
        assert!(!is_ready(&person, &Record { image: "a.io/c".into(), ..record.clone() }));
        unready(&person, &record.id).unwrap();
        assert!(!is_ready(&person, &record));
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn what_starts_by_itself_is_what_is_wanted_and_new_or_at_a_start_of_serve() {
        let (top, person, record) = someone();
        let id = record.id.clone();
        // `someone` makes the folder, not the record.
        person.replace(&record).unwrap();
        let old = Record { id: new_id().unwrap(), ..record.clone() };
        person.save(&old).unwrap();
        want(&person, &id).unwrap();
        // One from before, with no wish, never.
        assert_eq!(due(&person, true, false), std::slice::from_ref(&id));
        assert_eq!(due(&person, false, false), std::slice::from_ref(&id));
        assert!(is_any_wanted(&person));
        // Metered: nothing.
        assert_eq!(due(&person, true, true), Vec::<String>::new());
        // Tried: only when `serve` starts.
        write_wish(&person, &id, "tried").unwrap();
        assert_eq!(due(&person, false, false), Vec::<String>::new());
        assert_eq!(due(&person, true, false), std::slice::from_ref(&id));
        // There: no more.
        ready(&person, &record).unwrap();
        assert!(wish(&person, &id).is_none() && !is_any_wanted(&person));
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn a_metered_line_is_said_while_it_is_one_and_the_image_is_waited_for() {
        let (top, person, record) = someone();
        let network = top.join("state.json");
        let line = |said: &str| std::fs::write(&network, said).unwrap();
        let said = || setup_on(&person, &record, &network);
        want(&person, &record.id).unwrap();
        // No file, and one that cannot be read: not metered.
        assert_eq!(said(), json!({"state": "waiting"}));
        for not in ["x", r#"{"version":2,"metered":true}"#, r#"{"version":1,"metered":null}"#, r#"{"version":1,"metered":false}"#] {
            line(not);
            assert_eq!(said(), json!({"state": "waiting"}), "{not}");
        }
        line(r#"{"version":1,"metered":true}"#);
        assert_eq!(said(), json!({"state": "waiting", "reason": "metered"}));
        // One that no download starts for by itself is not waiting for the line.
        unwanted(&person, &record.id).unwrap();
        assert_eq!(said(), json!({"state": "waiting"}));
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn one_that_failed_for_the_network_and_is_wanted_waits_for_a_line_that_is_not_metered() {
        let (top, person, record) = someone();
        let network = top.join("state.json");
        let said = |metered: bool| {
            std::fs::write(&network, json!({"version": 1, "metered": metered}).to_string()).unwrap();
            setup_on(&person, &record, &network)
        };
        let failed = |reason: &str| {
            write_state(&person, &record.id, &json!({"token": "t", "state": "failed", "reason": reason, "at": 0})).unwrap();
        };
        let as_it_is = |reason: &str| json!({"state": "failed", "reason": reason});
        write_wish(&person, &record.id, "tried").unwrap();
        failed("no_network");
        assert_eq!(said(false), as_it_is("no_network"));
        assert_eq!(said(true), json!({"state": "waiting", "reason": "metered"}));
        // Another failure is the person's to try again, on any line.
        failed("disk_full");
        assert_eq!(said(true), as_it_is("disk_full"));
        // One that is wanted no more does not wait.
        failed("no_network");
        unwanted(&person, &record.id).unwrap();
        assert_eq!(said(true), as_it_is("no_network"));
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn a_download_that_was_cut_off_waits_and_has_not_failed() {
        let (top, person, record) = someone();
        person.replace(&record).unwrap();
        want(&person, &record.id).unwrap();
        registered(&person, &record.id, "t", None);
        over(&record.id, "t");
        assert_eq!(setup(&person, &record)["state"], "waiting");
        // On a metered line, what it left is taken away.
        assert!(due(&person, true, true).is_empty());
        assert!(read_state(&person, &record.id).is_none() && wish(&person, &record.id).is_some());
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn one_that_the_line_held_back_is_tried_by_the_next_list_and_a_stopped_one_not() {
        let (top, person, record) = someone();
        person.replace(&record).unwrap();
        let id = record.id.clone();
        write_wish(&person, &id, "tried").unwrap();
        assert!(due(&person, true, true).is_empty());
        assert_eq!(due(&person, false, false), std::slice::from_ref(&id));
        unwanted(&person, &id).unwrap();
        held_back(&person, &id).unwrap();
        assert!(due(&person, true, true).is_empty() && due(&person, false, false).is_empty());
        assert!(due(&person, true, false).is_empty() && wish(&person, &id).is_none());
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn only_a_lack_of_network_leaves_the_image_wanted() {
        let (top, person, record) = someone();
        for (said, kept) in [("no such host", true), ("no space left on device", false), ("manifest unknown", false),
                             ("unexpected EOF", false), ("something else", false)] {
            want(&person, &record.id).unwrap();
            registered(&person, &record.id, "t", None);
            finish(&person, &record.id, "t", Err(said.into()));
            assert_eq!(wish(&person, &record.id).is_some(), kept, "{said}");
        }
        // One that was left behind takes no wish away.
        want(&person, &record.id).unwrap();
        registered(&person, &record.id, "new", None);
        finish(&person, &record.id, "old", Err("something else".into()));
        assert!(wish(&person, &record.id).is_some());
        over(&record.id, "new");
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn a_download_that_was_stopped_starts_no_engine_and_writes_nothing() {
        let (top, person, record) = someone();
        registered(&person, &record.id, "t", None);
        forget(&person, &record.id).unwrap();
        // With no dev mode known here, a start of the engine would fail.
        download(&person, &record, "t").unwrap();
        finish(&person, &record.id, "t", Err("late".into()));
        assert!(read_state(&person, &record.id).is_none());
        assert!(!running().contains_key(&record.id));
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn one_that_was_left_behind_takes_nothing_from_the_next() {
        let (top, person, record) = someone();
        registered(&person, &record.id, "new", None);
        finish(&person, &record.id, "old", Err("no such host".into()));
        assert_eq!(setup(&person, &record), json!({"state": "fetching"}));
        finish(&person, &record.id, "new", Err("no such host".into()));
        assert_eq!(setup(&person, &record), json!({"state": "failed", "reason": "no_network"}));
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn a_second_try_is_told_apart_and_a_download_that_was_forgotten_is_none() {
        let (top, person, record) = someone();
        let id = record.id.as_str();
        let stalled = |token: &str| {
            running().insert(id.to_owned(), Active { token: token.into(), received: None, total: None, heard: None, is_stalled: true, is_forgotten: false });
        };
        let said = || {
            let found = downloads(&person);
            let of_this = |text: &str| text.split(';').filter(|p| p.starts_with(id)).collect::<String>();
            (of_this(&found.silent), of_this(&found.bytes))
        };
        stalled("first");
        let first = said();
        // Ended and asked for again between two looks of the teller.
        over(id, "first");
        stalled("second");
        assert_ne!(said().0, first.0);
        forget(&person, id).unwrap();
        assert_eq!(said(), (String::new(), String::new()));
        over(id, "second");
        std::fs::remove_dir_all(top).unwrap();
    }

}
