//! The sound family: the source `sound.output`, the default output's name, volume and mute, read
//! from the sound server through its own monitor (`pw-dump --monitor`) and set through its session
//! manager's tool (`wpctl`). Both are started by their path with an argument vector, never
//! through a shell, and every value that goes into an argument is checked first.
//!
//! What the app is told, one line each time it changes:
//! - `noService`: no sound server or session manager answers, or the monitor is not installed;
//! - a value: `isPresent` (false when the server has no default output), then the output's name,
//!   its volume (on the cubic scale the volume controls show: 1 is full, above 1 amplified) and
//!   whether it is muted, each `null` where the server does not say.
//!
//! A write comes on the input as a line, `{"write":"sound.output","id":N,"value":{"volume":0.4}}`
//! or `{…,"value":{"isMuted":true}}`. Its answer is a line with the same id and a result: `done`,
//! `refused` (the tool said no; `detail` holds its words), `unavailable` (no output, or no tool),
//! `invalid` (not a value this source takes) or `superseded` (a later write of the same kind, volume
//! or mute, replaced it before it ran). One write runs at a time; those that wait run in the order
//! they came. The value the app shows after a write is the one read back from the monitor.
//!
//! Nothing is polled: the monitor writes when something changes, and its reader sleeps in a read.
//! If the monitor ends (the server went away, or it could not connect), the value is `noService`
//! and the monitor is started again after a pause, 1 second doubled to 60.
use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Map, Value as Json, json};

use crate::dump::{Piece, Splitter};
use crate::lines;

const SOURCE: &str = "sound.output";
/// The longest object of the monitor's taken: a node with every parameter is about 14 KB.
const MAX_OBJECT: usize = 1 << 20;
/// The longest name passed on to the app.
const MAX_NAME: usize = 200;
/// The longest refusal passed on to the app.
const MAX_DETAIL: usize = 400;
const FIRST_PAUSE: Duration = Duration::from_secs(1);
const LAST_PAUSE: Duration = Duration::from_secs(60);

enum Event {
    Input(Vec<u8>),
    InputEnded,
    Object(Json),
    Malformed,
    End,
    MonitorEnded,
    Wrote(u64, Json),
}

/// Where the tools are: /usr/bin, or the folder KIT_SYSTEM_TOOLS names (stand-ins, for the checks).
fn tool(name: &str) -> PathBuf {
    match std::env::var_os("KIT_SYSTEM_TOOLS") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir).join(name),
        _ => PathBuf::from("/usr/bin").join(name),
    }
}

/// Reads the input and writes the source's lines until the input ends.
pub fn run() {
    let (tx, rx) = mpsc::channel::<Event>();
    let child: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
    crate::input::spawn({
        let tx = tx.clone();
        move |line| tx.send(Event::Input(line)).is_ok()
    }, {
        let tx = tx.clone();
        move || {
            let _ = tx.send(Event::InputEnded);
        }
    });

    let mut model = Model::default();
    let mut last = String::new();
    let mut pause = FIRST_PAUSE;
    let mut restart_at: Option<Instant> = None;
    let mut malformed = 0u64;
    let mut is_installed = start_monitor(&tx, &child);
    if !is_installed {
        send_state(&mut last, json!({ "source": SOURCE, "state": "noService" }));
    }
    let mut writing: Option<u64> = None;
    // The writes waiting, in the order they came, at most one of each kind (the tool's command).
    let mut queued: Vec<(u64, Vec<String>)> = Vec::new();

    loop {
        let event = match restart_at {
            Some(at) => match rx.recv_timeout(at.saturating_duration_since(Instant::now())) {
                Ok(e) => e,
                Err(RecvTimeoutError::Timeout) => {
                    restart_at = None;
                    is_installed = start_monitor(&tx, &child);
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => break,
            },
            None => match rx.recv() {
                Ok(e) => e,
                Err(_) => break,
            },
        };
        match event {
            Event::InputEnded => break,
            Event::Object(o) => model.apply(o),
            Event::Malformed => {
                malformed += 1;
                if malformed == 1 || malformed % 100 == 0 {
                    eprintln!("kit-system: sound: {malformed} object(s) of the monitor skipped (malformed or too long)");
                }
            }
            Event::End => {
                pause = FIRST_PAUSE;
                send_state(&mut last, model.line());
            }
            Event::MonitorEnded => {
                if let Some(mut c) = child.lock().unwrap().take() {
                    let _ = c.wait();
                }
                // What the server said is no longer known; a write now has no output to go to.
                model = Model::default();
                send_state(&mut last, json!({ "source": SOURCE, "state": "noService" }));
                if is_installed {
                    eprintln!("kit-system: sound: the monitor ended; started again in {} s", pause.as_secs());
                    restart_at = Some(Instant::now() + pause);
                    pause = (pause * 2).min(LAST_PAUSE);
                }
            }
            Event::Input(line) => {
                let (id, request) = match parse_write(&line, &model) {
                    Ok(w) => w,
                    Err((id, result)) => {
                        lines::send(&answer(id, result));
                        continue;
                    }
                };
                if writing.is_some() {
                    if let Some(at) = queued.iter().position(|(_, r)| r[0] == request[0]) {
                        let (old, _) = queued.remove(at);
                        lines::send(&answer(Some(old), json!({ "result": "superseded" })));
                    }
                    queued.push((id, request));
                } else {
                    writing = Some(id);
                    start_write(&tx, id, request);
                }
            }
            Event::Wrote(id, result) => {
                lines::send(&answer(Some(id), result));
                writing = None;
                if !queued.is_empty() {
                    let (next, request) = queued.remove(0);
                    writing = Some(next);
                    start_write(&tx, next, request);
                }
            }
        }
    }
    if let Some(mut c) = child.lock().unwrap().take() {
        let _ = c.kill();
        let _ = c.wait();
    }
    std::process::exit(0);
}

fn send_state(last: &mut String, line: Json) {
    let text = line.to_string();
    if text != *last {
        lines::send(&line);
        *last = text;
    }
}

fn answer(id: Option<u64>, mut result: Json) -> Json {
    result["source"] = json!(SOURCE);
    result["write"] = id.map_or(Json::Null, |id| json!(id));
    result
}

/// Starts the monitor and its reader. False when it is not installed (nothing will start it).
fn start_monitor(tx: &Sender<Event>, slot: &Arc<Mutex<Option<Child>>>) -> bool {
    let path = tool("pw-dump");
    let spawned = Command::new(&path)
        .args(["--monitor", "--no-colors"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let mut child = match spawned {
        Ok(c) => c,
        Err(e) => {
            eprintln!("kit-system: sound: the sound server's monitor {} cannot be started: {e}", path.display());
            let _ = tx.send(Event::MonitorEnded);
            return e.kind() != std::io::ErrorKind::NotFound;
        }
    };
    let mut stdout = child.stdout.take().expect("a piped output");
    *slot.lock().unwrap() = Some(child);
    let tx = tx.clone();
    std::thread::Builder::new()
        .name("kit-system-monitor".into())
        .spawn(move || {
            let mut splitter = Splitter::new(MAX_OBJECT);
            let mut buf = vec![0u8; 64 * 1024];
            let mut skipped = 0;
            loop {
                let n = match stdout.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => n,
                };
                let mut is_gone = false;
                splitter.feed(&buf[..n], &mut |piece| {
                    let event = match piece {
                        Piece::Object(bytes) => match serde_json::from_slice::<Json>(&bytes) {
                            Ok(o) if o.is_object() => Event::Object(o),
                            _ => Event::Malformed,
                        },
                        Piece::End => Event::End,
                    };
                    is_gone |= tx.send(event).is_err();
                });
                while skipped < splitter.oversized {
                    skipped += 1;
                    is_gone |= tx.send(Event::Malformed).is_err();
                }
                if is_gone {
                    return;
                }
            }
            let _ = tx.send(Event::MonitorEnded);
        })
        .expect("a thread for the monitor");
    true
}

/// The write a line asks for, as the tool's arguments; or its id and why it cannot be done.
fn parse_write(line: &[u8], model: &Model) -> Result<(u64, Vec<String>), (Option<u64>, Json)> {
    let invalid = |id| Err((id, json!({ "result": "invalid" })));
    let Ok(Json::Object(o)) = serde_json::from_slice::<Json>(line) else { return invalid(None) };
    let id = o.get("id").and_then(Json::as_u64);
    if o.get("write").and_then(Json::as_str) != Some(SOURCE) || id.is_none() {
        return invalid(id);
    }
    let id = id.unwrap();
    let Some(Json::Object(v)) = o.get("value") else { return invalid(Some(id)) };
    let action = match (v.len(), v.get("volume"), v.get("isMuted")) {
        (1, Some(Json::Number(n)), None) => match n.as_f64() {
            Some(x) if x.is_finite() && (0.0..=1.0).contains(&x) => vec!["set-volume".to_string(), format!("{x:.3}")],
            _ => return invalid(Some(id)),
        },
        (1, None, Some(Json::Bool(b))) => vec!["set-mute".to_string(), if *b { "1" } else { "0" }.to_string()],
        _ => return invalid(Some(id)),
    };
    let Some(node) = model.output_node() else { return Err((Some(id), json!({ "result": "unavailable" }))) };
    // The node is an integer of the server's, checked as one; the tool takes it as an argument.
    let mut args = vec![action[0].clone(), node.to_string()];
    args.extend(action.into_iter().skip(1));
    Ok((id, args))
}

/// Runs the tool on a thread of its own, and hands its result back.
fn start_write(tx: &Sender<Event>, id: u64, args: Vec<String>) {
    let tx = tx.clone();
    std::thread::spawn(move || {
        let path = tool("wpctl");
        let result = match Command::new(&path).args(&args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).output() {
            Ok(out) if out.status.success() => json!({ "result": "done" }),
            Ok(out) => {
                let detail = refusal_words(&String::from_utf8_lossy(&out.stderr));
                json!({ "result": "refused", "detail": detail.unwrap_or_else(|| format!("{}", out.status)) })
            }
            Err(e) => {
                eprintln!("kit-system: sound: the session manager's tool {} cannot be started: {e}", path.display());
                json!({ "result": "unavailable" })
            }
        };
        let _ = tx.send(Event::Wrote(id, result));
    });
}

/// The tool's own words for a refusal: its first line that is not one of the sound server's log
/// lines (`E 20:17:23.164620 mod.rt …`, which a client writes when it cannot reach a service of
/// its own) and not its usage text. Bounded.
fn refusal_words(stderr: &str) -> Option<String> {
    let is_log = |l: &str| {
        let b = l.as_bytes();
        b.len() > 10 && b[0].is_ascii_uppercase() && b[1] == b' ' && b[2].is_ascii_digit() && b[3].is_ascii_digit() && b[4] == b':'
    };
    stderr
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !is_log(l))
        .map(|l| l.chars().take(MAX_DETAIL).collect())
}

/// The server's objects as the monitor has described them, by id.
#[derive(Default)]
pub struct Model {
    objects: HashMap<u64, Map<String, Json>>,
}

impl Model {
    /// Takes one object of the monitor's. An object with `"info": null` is gone; another replaces
    /// what it names (its info's props and each of its params, its metadata by subject and key)
    /// and keeps the rest, so that a change that names only what changed is read right too.
    pub fn apply(&mut self, object: Json) {
        let Json::Object(o) = object else { return };
        let Some(id) = o.get("id").and_then(Json::as_u64) else { return };
        if matches!(o.get("info"), Some(Json::Null)) {
            self.objects.remove(&id);
            return;
        }
        let known = self.objects.entry(id).or_default();
        for (key, value) in o {
            let (is_info, is_metadata) = (key == "info", key == "metadata");
            match (known.get_mut(&key), value) {
                (Some(Json::Object(old)), Json::Object(new)) if is_info => {
                    for (k, v) in new {
                        let is_params = k == "params";
                        match (old.get_mut(&k), v) {
                            (Some(Json::Object(op)), Json::Object(np)) if is_params => op.extend(np),
                            (_, v) => {
                                old.insert(k, v);
                            }
                        }
                    }
                }
                (Some(Json::Array(old)), Json::Array(new)) if is_metadata => {
                    for entry in new {
                        let at = old.iter().position(|e| e.get("subject") == entry.get("subject") && e.get("key") == entry.get("key"));
                        let is_cleared = entry.get("value").is_none_or(Json::is_null);
                        match (at, is_cleared) {
                            (Some(i), true) => {
                                old.remove(i);
                            }
                            (Some(i), false) => old[i] = entry,
                            (None, false) => old.push(entry),
                            (None, true) => {}
                        }
                    }
                }
                (_, value) => {
                    known.insert(key, value);
                }
            }
        }
    }

    fn of_type<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = (u64, &'a Map<String, Json>)> + 'a {
        self.objects.iter().filter(move |(_, o)| o.get("type").and_then(Json::as_str) == Some(kind)).map(|(id, o)| (*id, o))
    }

    /// The session manager's "default" metadata, if it runs.
    fn defaults(&self) -> Option<&Map<String, Json>> {
        self.of_type("PipeWire:Interface:Metadata")
            .find(|(_, o)| o.get("props").and_then(|p| p.get("metadata.name")).and_then(Json::as_str) == Some("default"))
            .map(|(_, o)| o)
    }

    /// The default output's node name, from the "default" metadata (its value is JSON, as an
    /// object or as a string that holds one).
    fn default_name(&self) -> Option<String> {
        let entries = self.defaults()?.get("metadata")?.as_array()?;
        let entry = entries.iter().find(|e| e.get("subject").and_then(Json::as_u64) == Some(0)
            && e.get("key").and_then(Json::as_str) == Some("default.audio.sink"))?;
        let value = match entry.get("value")? {
            Json::String(s) => serde_json::from_str::<Json>(s).ok()?,
            v => v.clone(),
        };
        value.get("name")?.as_str().map(str::to_string)
    }

    fn output(&self) -> Option<(u64, &Map<String, Json>)> {
        let name = self.default_name()?;
        self.of_type("PipeWire:Interface:Node").find(|(_, o)| {
            let props = o.get("info").and_then(|i| i.get("props"));
            props.and_then(|p| p.get("node.name")).and_then(Json::as_str) == Some(name.as_str())
        })
    }

    /// The default output's node id, an integer of the server's.
    pub fn output_node(&self) -> Option<u64> {
        self.output().map(|(id, _)| id)
    }

    /// The source's line now.
    pub fn line(&self) -> Json {
        if self.defaults().is_none() {
            // The server answers, but no session manager has said which output is the default.
            return json!({ "source": SOURCE, "state": "noService" });
        }
        let Some((_, node)) = self.output() else {
            return json!({ "source": SOURCE, "state": "value", "value": { "isPresent": false, "name": null, "volume": null, "isMuted": null } });
        };
        let info = node.get("info");
        let props = info.and_then(|i| i.get("props"));
        let name = ["node.description", "node.nick", "node.name"]
            .iter()
            .find_map(|k| props.and_then(|p| p.get(*k)).and_then(Json::as_str))
            .map(|s| s.chars().take(MAX_NAME).collect::<String>());
        let volumes = info.and_then(|i| i.get("params")).and_then(|p| p.get("Props")).and_then(Json::as_array);
        let channel = volumes.and_then(|ps| ps.iter().find(|p| p.get("channelVolumes").is_some()));
        // The server keeps each channel's gain; the controls show its cube root (wpctl's scale).
        let volume = channel
            .and_then(|p| p.get("channelVolumes")).and_then(Json::as_array)
            .map(|vs| vs.iter().filter_map(Json::as_f64).filter(|v| v.is_finite() && *v >= 0.0).fold(None, |m: Option<f64>, v| Some(m.map_or(v, |m| m.max(v)))))
            .flatten()
            .map(|v| (v.cbrt() * 1000.0).round() / 1000.0);
        let is_muted = channel.and_then(|p| p.get("mute")).and_then(Json::as_bool);
        json!({ "source": SOURCE, "state": "value", "value": { "isPresent": true, "name": name, "volume": volume, "isMuted": is_muted } })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults(name: &str) -> Json {
        json!({ "id": 33, "type": "PipeWire:Interface:Metadata", "props": { "metadata.name": "default" },
                "metadata": [ { "subject": 0, "key": "default.audio.sink", "type": "Spa:String:JSON", "value": { "name": name } } ] })
    }

    fn node(id: u64, name: &str, gain: f64, mute: bool) -> Json {
        json!({ "id": id, "type": "PipeWire:Interface:Node",
                "info": { "props": { "node.name": name, "node.description": format!("{name} output"), "media.class": "Audio/Sink" },
                          "params": { "Props": [ { "volume": 1.0, "mute": mute, "channelVolumes": [gain, gain] }, { "params": [] } ] } } })
    }

    #[test]
    fn the_default_output() {
        let mut m = Model::default();
        m.apply(defaults("speakers"));
        m.apply(node(40, "headphones", 1.0, false));
        m.apply(node(41, "speakers", 0.064, false));
        assert_eq!(m.line()["value"], json!({ "isPresent": true, "name": "speakers output", "volume": 0.4, "isMuted": false }));
        assert_eq!(m.output_node(), Some(41));
    }

    #[test]
    fn no_session_manager_no_output_and_a_node_gone() {
        let mut m = Model::default();
        m.apply(node(41, "speakers", 1.0, false));
        assert_eq!(m.line()["state"], json!("noService"));
        m.apply(json!({ "id": 33, "type": "PipeWire:Interface:Metadata", "props": { "metadata.name": "default" }, "metadata": [] }));
        assert_eq!(m.line()["value"]["isPresent"], json!(false));
        m.apply(defaults("speakers"));
        assert_eq!(m.line()["value"]["isPresent"], json!(true));
        m.apply(json!({ "id": 41, "info": null }));
        assert_eq!(m.line()["value"]["isPresent"], json!(false));
    }

    #[test]
    fn a_change_that_names_only_what_changed() {
        let mut m = Model::default();
        m.apply(defaults("speakers"));
        m.apply(node(41, "speakers", 0.064, false));
        m.apply(json!({ "id": 41, "info": { "params": { "Props": [ { "mute": true, "channelVolumes": [0.125, 0.125] } ] } } }));
        assert_eq!(m.line()["value"], json!({ "isPresent": true, "name": "speakers output", "volume": 0.5, "isMuted": true }));
        // The default moves to another output, then is cleared.
        m.apply(node(40, "headphones", 1.0, false));
        m.apply(json!({ "id": 33, "metadata": [ { "subject": 0, "key": "default.audio.sink", "value": "{\"name\":\"headphones\"}" } ] }));
        assert_eq!(m.line()["value"]["name"], json!("headphones output"));
        m.apply(json!({ "id": 33, "metadata": [ { "subject": 0, "key": "default.audio.sink", "value": null } ] }));
        assert_eq!(m.line()["value"]["isPresent"], json!(false));
    }

    #[test]
    fn what_the_server_does_not_say_is_null() {
        let mut m = Model::default();
        m.apply(defaults("speakers"));
        m.apply(json!({ "id": 41, "type": "PipeWire:Interface:Node", "info": { "props": { "node.name": "speakers" } } }));
        assert_eq!(m.line()["value"], json!({ "isPresent": true, "name": "speakers", "volume": null, "isMuted": null }));
        // Nonsense in the volumes is not a volume.
        m.apply(json!({ "id": 41, "info": { "params": { "Props": [ { "channelVolumes": ["x", -1, null] } ] } } }));
        assert_eq!(m.line()["value"]["volume"], Json::Null);
    }

    #[test]
    fn objects_that_are_not_objects_or_have_no_id_are_ignored() {
        let mut m = Model::default();
        for o in [json!(1), json!("x"), json!([1]), json!({ "type": "PipeWire:Interface:Node" }), json!({ "id": -1 }), json!({ "id": "41" })] {
            m.apply(o);
        }
        assert!(m.objects.is_empty());
    }

    #[test]
    fn the_refusal_in_the_tools_words() {
        let stderr = "E 20:17:23.164620             mod.rt ../src/modules/module-rt.c:295:pw_rtkit_bus_get: Failed to connect\n\
                      W 20:17:23.164750             mod.rt ../src/modules/module-rt.c:975:rtkit_get_bus: Realtime scheduling disabled\n\
                      Object '99999' not found\n";
        assert_eq!(refusal_words(stderr).as_deref(), Some("Object '99999' not found"));
        let usage = "Error: Invalid volume argument. See wpctl set-volume --help\n\nUsage:\n  wpctl [OPTION…] COMMAND\n";
        assert_eq!(refusal_words(usage).as_deref(), Some("Error: Invalid volume argument. See wpctl set-volume --help"));
        assert_eq!(refusal_words(""), None);
        assert_eq!(refusal_words(&"x".repeat(5000)).map(|s| s.chars().count()), Some(MAX_DETAIL));
    }

    #[test]
    fn writes_are_checked_before_any_tool() {
        let mut m = Model::default();
        m.apply(defaults("speakers"));
        m.apply(node(41, "speakers", 0.064, false));
        let w = |s: &str| parse_write(s.as_bytes(), &m);
        assert_eq!(w(r#"{"write":"sound.output","id":1,"value":{"volume":0.25}}"#), Ok((1, vec!["set-volume".into(), "41".into(), "0.250".into()])));
        assert_eq!(w(r#"{"write":"sound.output","id":2,"value":{"isMuted":true}}"#), Ok((2, vec!["set-mute".into(), "41".into(), "1".into()])));
        for bad in [
            r#"{"write":"sound.output","id":3,"value":{"volume":1.5}}"#,
            r#"{"write":"sound.output","id":3,"value":{"volume":-0.1}}"#,
            r#"{"write":"sound.output","id":3,"value":{"volume":"0.5; rm -rf /"}}"#,
            r#"{"write":"sound.output","id":3,"value":{"volume":0.5,"isMuted":true}}"#,
            r#"{"write":"sound.output","id":3,"value":{"isMuted":"yes"}}"#,
            r#"{"write":"sound.output","id":3,"value":{}}"#,
            r#"{"write":"power.battery","id":3,"value":{"volume":0.5}}"#,
        ] {
            assert_eq!(w(bad), Err((Some(3), json!({ "result": "invalid" }))), "{bad}");
        }
        assert_eq!(w("not json"), Err((None, json!({ "result": "invalid" }))));
        assert_eq!(w(r#"{"write":"sound.output","id":-4,"value":{"volume":0.5}}"#), Err((None, json!({ "result": "invalid" }))));
        let empty = Model::default();
        assert_eq!(parse_write(br#"{"write":"sound.output","id":5,"value":{"volume":0.5}}"#, &empty), Err((Some(5), json!({ "result": "unavailable" }))));
    }
}
