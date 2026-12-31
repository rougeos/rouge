//! The image of an environment: which one the system makes environments from,
//! and its download into the engine's store at the first use, with how far it
//! is (spec 43). Nothing is downloaded before that.
//!
//! A download is one call to the engine's compatibility API, which says how far
//! each layer is. What says that the image is there is written only once the
//! engine says so itself, so a download that is cut off leaves "not there" and
//! the next try takes up the layers already stored.

use crate::record::{Person, Record, Res, dev_mode_of, new_id};
use crate::{client, is_there, link, start};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The one place that names the image of a new environment: the header line,
/// then the image's full name with its registry.
pub const NAMED: &str = "/usr/share/rouge-environments/image";
const HEADER: &str = "rouge-environment-image 1";
/// How long the engine may say nothing: unpacking a large layer is silent.
const SILENCE: Duration = Duration::from_secs(600);
/// How often how far it is, is written down.
const EVERY: Duration = Duration::from_millis(500);
/// The most of an answer's line that is read.
const LINE: u64 = 64 << 10;

/// The name in the file's text.
fn named(text: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next() != Some(HEADER) {
        return None;
    }
    let mut names = lines.filter(|l| !l.is_empty() && !l.starts_with('#'));
    let (name, more) = (names.next()?, names.next());
    let (registry, _) = name.split_once('/')?;
    let plain = !name.starts_with('-') && !name.chars().any(|c| c.is_control() || c.is_whitespace());
    // With its registry: a short name would be looked for wherever Podman likes.
    let full = registry == "localhost" || registry.contains(['.', ':']);
    (more.is_none() && plain && full).then(|| name.to_owned())
}

/// The image that a new environment starts from.
pub fn default_image() -> Res<String> {
    std::fs::read_to_string(NAMED)
        .ok()
        .as_deref()
        .and_then(named)
        .ok_or_else(|| format!("{NAMED}: names no image"))
}

fn state_of(person: &Person, id: &str) -> PathBuf {
    person.run_of(id).with_file_name(format!("fetch-{id}"))
}

/// Held for as long as a download goes on, by whoever makes it.
fn lock_of(person: &Person, id: &str) -> PathBuf {
    person.run_of(id).with_file_name(format!("fetch-{id}.lock"))
}

/// Written in the environment's folder once its image is there.
fn mark_of(person: &Person, id: &str) -> PathBuf {
    person.folder_of(id).join("image-ready")
}

/// `None`: another holds it, so a download goes on.
fn take(person: &Person, id: &str) -> Res<Option<File>> {
    let path = lock_of(person, id);
    let made = |e: std::io::Error| format!("{}: {e}", path.display());
    std::fs::create_dir_all(path.parent().ok_or("a path with no folder")?).map_err(made)?;
    let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&path).map_err(made)?;
    // SAFETY: a descriptor that is open.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } < 0 {
        return Ok(None);
    }
    Ok(Some(file))
}

fn read_state(person: &Person, id: &str) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(state_of(person, id)).ok()?).ok()
}

fn write_state(person: &Person, id: &str, state: &Value) {
    let path = state_of(person, id);
    let new = path.with_extension("new");
    if let Err(e) = std::fs::write(&new, state.to_string()).and_then(|()| std::fs::rename(&new, &path)) {
        rouge_peer::log!("rouge-env: {}: {e}", path.display());
    }
}

/// That the image of this record is in the store.
pub fn is_ready(person: &Person, record: &Record) -> bool {
    std::fs::read_to_string(mark_of(person, &record.id)).is_ok_and(|name| name == record.image)
}

pub fn ready(person: &Person, record: &Record) {
    if !is_ready(person, record)
        && let Err(e) = std::fs::write(mark_of(person, &record.id), &record.image)
    {
        rouge_peer::log!("rouge-env: the mark of the image of {}: {e}", record.id);
    }
}

/// `setup` of `List`. Starts nothing.
pub fn setup(person: &Person, record: &Record) -> Value {
    if is_ready(person, record) {
        return json!({"state": "ready"});
    }
    let Some(mut said) = read_state(person, &record.id) else {
        return json!({"state": "waiting"});
    };
    // Nobody holds the lock: whoever downloaded has gone without a word.
    if said["state"] == "fetching" && take(person, &record.id).is_ok_and(|free| free.is_some()) {
        said = json!({"state": "failed", "reason": "broken"});
    }
    said.as_object_mut().map(|s| s.remove("token"));
    said
}

/// Ends what is said of a download, so that the one who makes it writes no
/// more. With the environment's lock; the engine's end then ends the download.
pub fn forget(person: &Person, id: &str) {
    let _ = std::fs::remove_file(state_of(person, id));
}

/// Downloads the image of `id` where it is not there, in a thread of this
/// process, and returns at once. Not with the environment's lock.
pub fn fetch(person: &Person, id: &str) -> Res<()> {
    let record = person.load(id)?;
    if is_ready(person, &record) {
        return Ok(());
    }
    // One that goes on is left to go on.
    let Some(held) = take(person, id)? else {
        return Ok(());
    };
    let token = new_id()?;
    write_state(person, id, &json!({"token": token, "state": "fetching"}));
    link::changed(person);
    let own = Person { uid: person.uid, home: person.home.clone(), runtime: person.runtime.clone() };
    let id = id.to_owned();
    std::thread::Builder::new()
        .spawn(move || {
            let _held = held;
            let done = download(&own, &record, &token);
            finish(&own, &id, &token, done);
        })
        .map_err(|e| format!("a thread: {e}"))?;
    Ok(())
}

/// Writes `state` where the download is still the one that is wanted: with the
/// environment's lock, so that `Stop` and `Remove` are not written over.
fn say(person: &Person, id: &str, token: &str, state: Option<&Value>) -> bool {
    let Ok(_lock) = person.lock(id) else {
        return false;
    };
    if read_state(person, id).is_none_or(|s| s["token"] != token) {
        return false;
    }
    match state {
        Some(state) => write_state(person, id, state),
        None => forget(person, id),
    }
    true
}

fn finish(person: &Person, id: &str, token: &str, done: Res<()>) {
    let failed = match &done {
        Ok(()) => None,
        // Dev mode going off ended the engine: nothing failed.
        Err(_) if dev_mode_of(person.uid) != Some(true) => None,
        Err(e) => {
            rouge_peer::log!("rouge-env: the image of {id} is not downloaded: {e}");
            Some(json!({"token": token, "state": "failed", "reason": reason(e)}))
        }
    };
    if say(person, id, token, failed.as_ref()) {
        link::changed(person);
    }
}

fn download(person: &Person, record: &Record, token: &str) -> Res<()> {
    let id = &record.id;
    {
        let _lock = person.lock(id)?;
        start(person, record)?;
    }
    let there = || {
        let mut exists = client(person, id);
        exists.args(["image", "exists", &record.image]);
        is_there(exists)
    };
    if !there()? {
        let mut last = None::<Instant>;
        pull(&person.socket_of(id), &record.image, |received, total| {
            if last.is_some_and(|at| at.elapsed() < EVERY) {
                return true;
            }
            last = Some(Instant::now());
            let state = json!({"token": token, "state": "fetching", "received": received, "total": total});
            say(person, id, token, Some(&state))
        })?;
        // A stream that was cut off says nothing of its own.
        if !there()? {
            return Err("unexpected EOF: the download ended with no image".into());
        }
    }
    let _lock = person.lock(id)?;
    // Not for a record that was removed, or a download that was stopped.
    if read_state(person, id).is_some_and(|s| s["token"] == token) {
        ready(person, record);
    }
    Ok(())
}

/// What the person can do something about, from the engine's words.
fn reason(said: &str) -> &'static str {
    let has = |words: &[&str]| words.iter().any(|w| said.contains(w));
    if has(&["no space left on device", "disk quota exceeded"]) {
        "disk_full"
    } else if has(&["unexpected EOF", "writing blob", "digest did not match", "does not match", "connection reset"]) {
        "broken"
    } else if has(&[
        "no network",
        "dial tcp",
        "dial udp",
        "no such host",
        "connection refused",
        "network is unreachable",
        "no route to host",
        "i/o timeout",
        "TLS handshake timeout",
        "server misbehaving",
        "temporary failure in name resolution",
    ]) {
        "no_network"
    } else if has(&["manifest unknown", "name unknown", "repository not found", "reading manifest"]) {
        "not_found"
    } else {
        "failed"
    }
}

/// How far the layers are: each one's bytes by its id.
#[derive(Default)]
struct Layers(HashMap<String, (u64, u64)>);

impl Layers {
    /// Takes one line of the engine's answer. `Err`: what it says went wrong.
    fn heard(&mut self, line: &[u8]) -> Res<()> {
        let Ok(said) = serde_json::from_slice::<Value>(line) else {
            return Ok(());
        };
        if let Some(error) = said.get("error").and_then(Value::as_str) {
            return Err(error.to_owned());
        }
        let Some(id) = said.get("id").and_then(Value::as_str) else {
            return Ok(());
        };
        let number = |name| said["progressDetail"][name].as_u64();
        if let (Some(current), Some(total)) = (number("current"), number("total")) {
            self.0.insert(id.to_owned(), (current.min(total), total));
        } else if said["status"] == "Download complete"
            && let Some(layer) = self.0.get_mut(id)
        {
            layer.0 = layer.1;
        }
        Ok(())
    }

    fn sum(&self) -> (Option<u64>, Option<u64>) {
        let sum = |pick: fn(&(u64, u64)) -> u64| (!self.0.is_empty()).then(|| self.0.values().map(pick).sum());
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

/// Pulls `image` through the engine at `socket`. `tell` hears the bytes so
/// far, and says whether to go on. HTTP/1.0: the answer is not cut in pieces
/// and ends with the connection.
fn pull(socket: &Path, image: &str, mut tell: impl FnMut(Option<u64>, Option<u64>) -> bool) -> Res<()> {
    let failed = |e: std::io::Error| format!("the engine: {e}");
    let mut engine = UnixStream::connect(socket).map_err(failed)?;
    engine.set_read_timeout(Some(SILENCE)).map_err(failed)?;
    write!(
        engine,
        "POST /v1.41/images/create?fromImage={} HTTP/1.0\r\nHost: engine\r\nContent-Length: 0\r\n\r\n",
        encoded(image)
    )
    .map_err(failed)?;
    let mut answer = BufReader::new(engine);
    let mut line = Vec::new();
    let mut next = |line: &mut Vec<u8>| {
        line.clear();
        (&mut answer).take(LINE).read_until(b'\n', line).map_err(failed)
    };
    next(&mut line)?;
    let taken = line.split(|&b| b == b' ').nth(1) == Some(b"200");
    while next(&mut line)? > 0 && line != b"\r\n" {}
    let mut layers = Layers::default();
    while next(&mut line)? > 0 {
        if !taken {
            let said: Value = serde_json::from_slice(&line).unwrap_or_default();
            return Err(said["message"].as_str().unwrap_or("the engine refused").to_owned());
        }
        layers.heard(&line)?;
        let (received, total) = layers.sum();
        if !tell(received, total) {
            return Err("stopped".into());
        }
    }
    if taken { Ok(()) } else { Err("the engine refused".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_image_is_named_once_and_with_its_registry() {
        let of = |text: &str| named(&format!("{HEADER}\n{text}"));
        assert_eq!(of("# why\nquay.io/a/b:1\n").as_deref(), Some("quay.io/a/b:1"));
        assert_eq!(of("127.0.0.1:5000/b\n").as_deref(), Some("127.0.0.1:5000/b"));
        for bad in ["", "debian:trixie\n", "library/debian\n", "quay.io/a b\n", "a.io/x\nb.io/y\n", "-x.io/a\n"] {
            assert_eq!(of(bad), None, "{bad:?}");
        }
        assert_eq!(named("quay.io/a/b\n"), None, "no header");
        // The file that goes into the image.
        assert!(named(include_str!("../../image")).is_some());
    }

    #[test]
    fn the_engine_says_how_far_each_layer_is_and_what_went_wrong() {
        let mut layers = Layers::default();
        let mut heard = |line: &str| layers.heard(line.as_bytes()).map(|()| layers.sum());
        assert_eq!(heard(r#"{"status":"Pulling fs layer","progressDetail":{},"id":"a"}"#), Ok((None, None)));
        heard(r#"{"status":"Downloading","progressDetail":{"current":1,"total":10},"id":"a"}"#).unwrap();
        let two = heard(r#"{"status":"Downloading","progressDetail":{"current":5,"total":20},"id":"b"}"#);
        assert_eq!(two, Ok((Some(6), Some(30))));
        assert_eq!(heard(r#"{"status":"Download complete","progressDetail":{},"id":"a"}"#), Ok((Some(15), Some(30))));
        assert_eq!(heard(r#"{"error":"no","errorDetail":{}}"#), Err("no".into()));
    }

    #[test]
    fn a_reason_is_one_the_person_can_act_on() {
        for (said, want) in [
            ("writing blob: unpacking failed: write /f1: no space left on device", "disk_full"),
            ("writing blob: storing blob to file: happened during read: unexpected EOF", "broken"),
            ("pinging container registry x: Get \"https://x/v2/\": dial tcp 1.2.3.4:5: connect: connection refused", "no_network"),
            ("lookup nohost.invalid: no such host", "no_network"),
            ("the engine did not start: no network of yours ()", "no_network"),
            ("reading manifest 1 in x/y: manifest unknown", "not_found"),
            ("something else", "failed"),
        ] {
            assert_eq!(reason(said), want, "{said}");
        }
    }

    #[test]
    fn what_is_said_of_a_download_is_not_believed_once_nobody_holds_it() {
        let top = std::env::temp_dir().join(format!("rouge-env-fetch-{}", new_id().unwrap()));
        let person = Person { uid: 0, home: top.join("home"), runtime: top.join("run") };
        let record = Record { id: "0123456789ab".into(), name: "n".into(), image: "a.io/b".into(), folders: Vec::new() };
        std::fs::create_dir_all(person.folder_of(&record.id)).unwrap();
        assert_eq!(setup(&person, &record)["state"], "waiting");
        let held = take(&person, &record.id).unwrap().unwrap();
        write_state(&person, &record.id, &json!({"token": "t", "state": "fetching", "total": 3}));
        assert_eq!(setup(&person, &record), json!({"state": "fetching", "total": 3}));
        drop(held);
        assert_eq!(setup(&person, &record), json!({"state": "failed", "reason": "broken"}));
        ready(&person, &record);
        assert_eq!(setup(&person, &record), json!({"state": "ready"}));
        // Another image is not there.
        assert!(!is_ready(&person, &Record { image: "a.io/c".into(), ..record }));
        std::fs::remove_dir_all(top).unwrap();
    }
}
