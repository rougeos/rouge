//! The sound family: the source `sound.output`, the default output's name, volume and mute, and
//! the source `sound.devices`, the outputs and inputs there are and which of each is the default,
//! read from the sound server through its own monitor (`pw-dump --monitor`) and set through its
//! session manager's tool (`wpctl`). Both are started by their path with an argument vector, never
//! through a shell, and every value that goes into an argument is checked first.
//!
//! What the app is told, one line each time it changes:
//! - `noService`: no sound server or session manager answers, or the monitor is not installed;
//! - a value: `isPresent` (false when the server has no default output), then the output's name,
//!   its kind and number (below), its volume (on the cubic scale the volume controls show: 1 is
//!   full, above 1 amplified) and whether it is muted, each `null` where the server does not say.
//!   What a position of that scale is in the server's gain is the output's curve (loudness.rs):
//!   macOS's, over the range of the output's own control where it is known (T2922).
//!
//! A write comes on the input as a line, `{"write":"sound.output","id":N,"value":{"volume":0.4}}`
//! or `{…,"value":{"isMuted":true}}`. Its answer is a line with the same id and a result: `done`,
//! `refused` (the tool said no; `detail` holds its words), `unavailable` (no output, or no tool),
//! `invalid` (not a value this source takes) or `superseded` (a later write of the same kind, volume
//! or mute, replaced it before it ran). One write runs at a time; those that wait run in the order
//! they came. The value the app shows after a write is the one read back from the monitor.
//!
//! `sound.devices` is served while the app says that it watches it: `noService` as above, or
//! `{"outputs":[{"id":29,"name":"Speakers","kind":"speakers","number":null,"isDefault":true}],"inputs":[…]}`,
//! and with `"disconnectedOutputs":[…]` and `"disconnectedInputs":[…]` beside those two, each list in
//! the order of the ids. A socket with nothing connected (its node has routes of its card's device and
//! each says `available: "no"`) is in a `disconnected` list, in the same form, and not in `outputs` or
//! `inputs`; unless it is the default, which stays in those and in no other. One line holds all four
//! lists, so a plug moves a device from one to the other at once.
//! Its writes are `{"output":29}` and `{"input":31}`, the id of a
//! device in `outputs` or `inputs`; `unavailable` for one that is not there. The choice is the session manager's to
//! keep.
//!
//! A device's `kind` is the base system's word for a socket of the computer (`headphones`), from which
//! the app names it in the person's language, and `number` tells apart those that would read the same:
//! 2 for the second (os/docs/sound.md). What has a name of its own has no kind, and its name holds the
//! number.
//!
//! The family also serves `sound.levels.N`, what the output plays as N numbers (levels.rs), while
//! the app says that it watches one: `{"watch":["sound.levels.5"]}`.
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
use crate::levels::Levels;
use crate::lines;
use crate::loudness::{self, Controls, Curve};
use crate::player::clean;

const SOURCE: &str = "sound.output";
const DEVICES: &str = "sound.devices";
/// The longest object of the monitor's taken: a node with every parameter is about 14 KB.
const MAX_OBJECT: usize = 1 << 20;
/// The longest name passed on to the app.
const MAX_NAME: usize = 200;
/// The longest word for a device's kind passed on to the app.
const MAX_KIND: usize = 40;
/// The longest refusal passed on to the app.
const MAX_DETAIL: usize = 400;
/// How long the session manager's tool may take to set a value before it is ended and the write
/// answered `unknown`, as it may have set it. It takes milliseconds against a server that answers (README.md).
const TOOL_LIMIT: Duration = Duration::from_secs(2);
const FIRST_PAUSE: Duration = Duration::from_secs(1);
const LAST_PAUSE: Duration = Duration::from_secs(60);

enum Event {
    Input(Vec<u8>),
    InputEnded,
    Object(Json),
    Malformed,
    End,
    MonitorEnded,
    /// A write's tool closed its error output; its words, bounded.
    ToolSaid(u64, Vec<u8>),
}

/// What a write sets. A later write of the same kind replaces one that waits.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Volume,
    Mute,
    Output,
    Input,
}

impl Kind {
    fn source(self) -> &'static str {
        match self {
            Kind::Volume | Kind::Mute => SOURCE,
            Kind::Output | Kind::Input => DEVICES,
        }
    }
}

/// A write whose tool is running. The loop holds the tool's process, ends it past its bound and
/// reaps it; a thread of its own only reads its error output.
struct Running {
    id: u64,
    source: &'static str,
    child: Child,
    deadline: Instant,
    /// Its words, once its error output is closed; then the loop looks for its end.
    words: Option<Vec<u8>>,
    /// When the loop looks again for the end of a tool that has closed its error output, and the
    /// wait before the look after it.
    recheck: Option<Instant>,
    step: Duration,
}

impl Running {
    /// The write's result, once the tool has ended.
    fn result(&mut self) -> Option<Json> {
        let status = match self.child.try_wait() {
            Ok(Some(status)) => status,
            Ok(None) => return None,
            Err(_) => return Some(json!({ "result": "unknown" })),
        };
        Some(if status.success() {
            json!({ "result": "done" })
        } else {
            let detail = refusal_words(&String::from_utf8_lossy(self.words.as_deref().unwrap_or_default()));
            json!({ "result": "refused", "detail": detail.unwrap_or_else(|| format!("{status}")) })
        })
    }

    /// Ends the tool and reaps it.
    fn end(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// After a tool closes its error output, how soon the loop looks for its end: it is ending then,
/// so the first look nearly always finds it; the looks space out up to the bound.
const FIRST_RECHECK: Duration = Duration::from_millis(5);
const LAST_RECHECK: Duration = Duration::from_millis(200);

/// Where the tools are: /usr/bin, or the folder KIT_SYSTEM_TOOLS names (stand-ins, for the checks).
/// The variable stays in the helper that ships: the helper runs as the app, with the app's own
/// privileges and environment, so whoever can set it can already run anything as that app, and no
/// boundary is crossed by honouring it.
pub fn tool(name: &str) -> PathBuf {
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
    let mut levels = Levels::default();
    let mut had_output = false;
    let mut last = String::new();
    let mut last_devices = String::new();
    let mut is_devices_watched = false;
    // The server, or its absence, has been heard from: before that there is nothing to say.
    let mut is_heard = false;
    let mut pause = FIRST_PAUSE;
    let mut restart_at: Option<Instant> = None;
    let mut malformed = 0u64;
    let mut is_installed = start_monitor(&tx, &child);
    if !is_installed {
        send_state(&mut last, json!({ "source": SOURCE, "state": "noService" }));
    }
    let mut writing: Option<Running> = None;
    // The writes waiting, in the order they came, at most one of each kind (the tool's command).
    let mut queued: Vec<(u64, Kind, Vec<String>)> = Vec::new();

    loop {
        // Nothing is polled at rest: the loop sleeps on its channel until an event, or until the
        // monitor's pause or a running tool's bound ends (or, for a tool that has closed its
        // error output, until the next look for its end).
        let next = [restart_at, writing.as_ref().map(|w| w.deadline), writing.as_ref().and_then(|w| w.recheck)]
            .into_iter().flatten().min();
        let event = match next {
            Some(at) => match rx.recv_timeout(at.saturating_duration_since(Instant::now())) {
                Ok(e) => e,
                Err(RecvTimeoutError::Timeout) => {
                    let now = Instant::now();
                    if let Some(w) = writing.as_mut().filter(|w| w.recheck.is_some_and(|at| at <= now)) {
                        match w.result() {
                            Some(result) => {
                                lines::send(&answer(w.source, Some(w.id), result));
                                writing = next_write(&tx, &mut queued);
                            }
                            None => {
                                w.step = (w.step * 2).min(LAST_RECHECK);
                                w.recheck = Some(now + w.step);
                            }
                        }
                    }
                    if let Some(w) = writing.take_if(|w| w.deadline <= now) {
                        // A tool that does not answer is ended and reaped, whatever it has
                        // closed, and the next write goes on.
                        let (id, source) = (w.id, w.source);
                        w.end();
                        eprintln!("kit-system: sound: the session manager's tool did not answer in {} s; ended", TOOL_LIMIT.as_secs());
                        let detail = format!("the session manager's tool did not answer in {} s", TOOL_LIMIT.as_secs());
                        // (It may have set the value before it stopped answering.)
                        lines::send(&answer(source, Some(id), json!({ "result": "unknown", "detail": detail })));
                        writing = next_write(&tx, &mut queued);
                    }
                    if restart_at.is_some_and(|at| at <= now) {
                        restart_at = None;
                        is_installed = start_monitor(&tx, &child);
                    }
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
                if malformed == 1 || malformed.is_multiple_of(100) {
                    eprintln!("kit-system: sound: {malformed} object(s) of the monitor skipped (malformed or too long)");
                }
            }
            Event::End => {
                pause = FIRST_PAUSE;
                send_state(&mut last, model.line());
                is_heard = true;
                if is_devices_watched {
                    send_state(&mut last_devices, model.devices_line());
                }
                let has_output = model.output_node().is_some();
                if has_output && !had_output {
                    levels.output_appeared();
                }
                had_output = has_output;
            }
            Event::MonitorEnded => {
                if let Some(mut c) = child.lock().unwrap().take() {
                    let _ = c.wait();
                }
                // What the server said is no longer known; a write now has no output to go to.
                model = Model::default();
                had_output = false;
                send_state(&mut last, json!({ "source": SOURCE, "state": "noService" }));
                is_heard = true;
                if is_devices_watched {
                    send_state(&mut last_devices, json!({ "source": DEVICES, "state": "noService" }));
                }
                if is_installed {
                    eprintln!("kit-system: sound: the monitor ended; started again in {} s", pause.as_secs());
                    restart_at = Some(Instant::now() + pause);
                    pause = (pause * 2).min(LAST_PAUSE);
                }
            }
            Event::Input(line) => {
                if let Some(names) = watched(&line) {
                    levels.watch(&names);
                    let was_watched = is_devices_watched;
                    is_devices_watched = names.iter().any(|n| n.as_str() == Some(DEVICES));
                    if is_devices_watched && !was_watched && is_heard {
                        // Said again whatever was last said: the app has forgotten it.
                        last_devices.clear();
                        let is_gone = child.lock().unwrap().is_none();
                        let now = if is_gone { json!({ "source": DEVICES, "state": "noService" }) } else { model.devices_line() };
                        send_state(&mut last_devices, now);
                    }
                    continue;
                }
                let (id, kind, request) = match parse_write(&line, &model) {
                    Ok(w) => w,
                    Err((source, id, result)) => {
                        lines::send(&answer(source, id, result));
                        continue;
                    }
                };
                if let Some(at) = queued.iter().position(|(_, k, _)| *k == kind) {
                    let (old, _, _) = queued.remove(at);
                    lines::send(&answer(kind.source(), Some(old), json!({ "result": "superseded" })));
                }
                queued.push((id, kind, request));
                if writing.is_none() {
                    writing = next_write(&tx, &mut queued);
                }
            }
            Event::ToolSaid(id, words) => {
                // A tool ended past its bound says so late: it was answered already.
                let Some(w) = writing.as_mut().filter(|w| w.id == id) else { continue };
                w.words = Some(words);
                match w.result() {
                    Some(result) => {
                        lines::send(&answer(w.source, Some(id), result));
                        writing = next_write(&tx, &mut queued);
                    }
                    // Its output is closed but it has not ended yet: look again shortly.
                    None => w.recheck = Some(Instant::now() + w.step),
                }
            }
        }
    }
    if let Some(mut c) = child.lock().unwrap().take() {
        let _ = c.kill();
        let _ = c.wait();
    }
    if let Some(w) = writing {
        w.end();
    }
    levels.stop();
    std::process::exit(0);
}

fn send_state(last: &mut String, line: Json) {
    let text = line.to_string();
    if text != *last {
        lines::send(&line);
        *last = text;
    }
}

fn answer(source: &str, id: Option<u64>, mut result: Json) -> Json {
    result["source"] = json!(source);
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

/// The names of a line that says what is watched, `{"watch":[…]}`.
fn watched(line: &[u8]) -> Option<Vec<Json>> {
    match serde_json::from_slice::<Json>(line).ok()?.get_mut("watch")?.take() {
        Json::Array(names) => Some(names),
        _ => None,
    }
}

/// Why a write cannot be done: the source it named, its id and its result.
type NotWritten = (&'static str, Option<u64>, Json);

/// The write a line asks for, as the tool's arguments; or why it cannot be done.
fn parse_write(line: &[u8], model: &Model) -> Result<(u64, Kind, Vec<String>), NotWritten> {
    let invalid = |source, id| Err((source, id, json!({ "result": "invalid" })));
    let Ok(Json::Object(o)) = serde_json::from_slice::<Json>(line) else { return invalid(SOURCE, None) };
    let id = o.get("id").and_then(Json::as_u64);
    let source = match o.get("write").and_then(Json::as_str) {
        Some(SOURCE) => SOURCE,
        Some(DEVICES) => DEVICES,
        _ => return invalid(SOURCE, id),
    };
    let Some(id) = id else { return invalid(source, None) };
    let Some(Json::Object(v)) = o.get("value") else { return invalid(source, Some(id)) };
    let unavailable = (source, Some(id), json!({ "result": "unavailable" }));
    let Some((key, value)) = v.iter().next().filter(|_| v.len() == 1) else { return invalid(source, Some(id)) };
    let (kind, set) = match (source, key.as_str(), value) {
        (SOURCE, "volume", Json::Number(n)) => match n.as_f64() {
            Some(x) if x.is_finite() && (0.0..=1.0).contains(&x) => (Kind::Volume, tool_volume(model.output_curve(), x)),
            _ => return invalid(source, Some(id)),
        },
        (SOURCE, "isMuted", Json::Bool(b)) => (Kind::Mute, if *b { "1" } else { "0" }.to_string()),
        (DEVICES, "output" | "input", value) => {
            let Some(node) = value.as_u64() else { return invalid(source, Some(id)) };
            let kind = if key == "output" { Kind::Output } else { Kind::Input };
            // Only a device that is in the list: the tool is given a number checked against it.
            if !model.devices(kind == Kind::Output, true).iter().any(|(there, _)| *there == node) {
                return Err(unavailable);
            }
            return Ok((id, kind, vec!["set-default".to_string(), node.to_string()]));
        }
        _ => return invalid(source, Some(id)),
    };
    let Some(node) = model.output_node() else { return Err(unavailable) };
    // The node is an integer of the server's, checked as one; the tool takes it as an argument.
    let command = if kind == Kind::Volume { "set-volume" } else { "set-mute" };
    Ok((id, kind, vec![command.to_string(), node.to_string(), set]))
}

/// The figure the tool takes for a position: it cubes it, so for another curve it is the cube root of
/// that curve's gain, with the decimals that keep the position to a thousandth.
fn tool_volume(curve: Curve, position: f64) -> String {
    match curve {
        Curve::Cube => format!("{position:.3}"),
        Curve::Mac(_) => format!("{:.6}", curve.gain(position).cbrt()),
    }
}

/// The curve of a card. With `KIT_SYSTEM_TOOLS` set (the checks' stand-ins), no real card is read:
/// what a card answers is read from `cards/card-N.json` of that folder, and a card with no such file
/// has an unknown range.
fn card_curve(number: u32) -> Curve {
    match std::env::var_os("KIT_SYSTEM_TOOLS") {
        Some(dir) if !dir.is_empty() => {
            let path = PathBuf::from(dir).join("cards").join(format!("card-{number}.json"));
            let recorded = std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok());
            Curve::of_range(recorded.and_then(|r| loudness::range_of(&Recorded(r))))
        }
        _ => loudness::curve_of_card(number),
    }
}

/// A card's answers as recorded: `{"controls":[[3,"PCM Playback Volume"]],"tlv":{"3":[4,8,…]}}`.
struct Recorded(Json);

impl Controls for Recorded {
    fn list(&self) -> Option<Vec<(u32, String)>> {
        self.0.get("controls")?.as_array()?.iter()
            .map(|c| Some((u32::try_from(c.get(0)?.as_u64()?).ok()?, c.get(1)?.as_str()?.to_owned())))
            .collect()
    }

    fn tlv(&self, control: u32) -> Option<Vec<u32>> {
        self.0.get("tlv")?.get(control.to_string())?.as_array()?.iter()
            .map(|w| w.as_i64().map(|w| w as u32))
            .collect()
    }
}

/// Starts the next write that waits, if any; a tool that cannot be started is answered at once.
fn next_write(tx: &Sender<Event>, queued: &mut Vec<(u64, Kind, Vec<String>)>) -> Option<Running> {
    while !queued.is_empty() {
        let (id, kind, args) = queued.remove(0);
        match start_write(tx, id, kind, args) {
            Ok(running) => return Some(running),
            Err(result) => lines::send(&answer(kind.source(), Some(id), result)),
        }
    }
    None
}

/// Starts the tool; a thread of its own reads its error output and hands its words back.
fn start_write(tx: &Sender<Event>, id: u64, kind: Kind, args: Vec<String>) -> Result<Running, Json> {
    let path = tool("wpctl");
    let spawned = Command::new(&path).args(&args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn();
    let mut child = spawned.map_err(|e| {
        eprintln!("kit-system: sound: the session manager's tool {} cannot be started: {e}", path.display());
        json!({ "result": "unavailable" })
    })?;
    let mut stderr = child.stderr.take().expect("a piped error output");
    let tx = tx.clone();
    std::thread::spawn(move || {
        // Its words, bounded; the rest is read and dropped, so that the tool never waits on a full pipe.
        let mut words = Vec::new();
        let _ = (&mut stderr).take(64 * 1024).read_to_end(&mut words);
        let _ = std::io::copy(&mut stderr, &mut std::io::sink());
        let _ = tx.send(Event::ToolSaid(id, words));
    });
    Ok(Running { id, source: kind.source(), child, deadline: Instant::now() + TOOL_LIMIT, words: None, recheck: None, step: FIRST_RECHECK })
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

/// The most output nodes kept. A desktop's server has some tens; any local program can make the
/// server hold more, and each would cost every app that watches sound. Past the cap a new node is
/// not kept, and while one is missing a default output that is not among those kept is unknown.
const MAX_NODES: usize = 256;
/// The longest node name kept, to match the default's against.
const MAX_KEPT_NAME: usize = 1024;
/// The most cards kept, and the most places (`card.profile.device`) of each. Past them a node is
/// listed, as one whose card says nothing.
const MAX_CARDS: usize = 64;
const MAX_PLACES: usize = 256;

/// What the sources read of the server, and nothing else: the session manager's "default"
/// metadata (the default output's and input's names) and, of each node, its names, its kind and
/// number, its class, its loudest channel's gain, its mute and its place on its card; and, of each
/// card (the server's Device), whether anything can be connected at each place, what the route in use
/// says of who does the volume there, and the sound card's number (for its curve). The monitor describes
/// every object of the server (clients, ports, links, up to 1 MiB each); the rest is dropped as it is
/// read.
#[derive(Default)]
pub struct Model {
    nodes: HashMap<u64, Node>,
    cards: HashMap<u64, Card>,
    /// The "default" metadata's id, and the default output's and input's names it holds.
    defaults: Option<(u64, [Option<String>; 2])>,
    /// A node was not kept for the cap, until the monitor starts again.
    is_incomplete: bool,
}

#[derive(Default)]
struct Card {
    /// By place: whether every route there says that nothing is connected.
    empty: HashMap<u64, bool>,
    /// By place, of the route in use: whether the card's control does the volume there
    /// (`route.hw-volume`), and whether the route says a step of its volume (`volumeStep`).
    in_use: HashMap<u64, (Option<bool>, bool)>,
    /// A Bluetooth device (`device.api` is `bluez5`).
    is_bluetooth: bool,
    /// The ALSA card's number and its curve, read once.
    curve: Option<(u32, Curve)>,
}

#[derive(Default)]
struct Node {
    /// node.description, node.nick and node.name, in the order a name is chosen.
    names: [Option<String>; 3],
    /// rouge.sound.kind and rouge.sound.number, which the base system gives with the name.
    kind: Option<String>,
    number: Option<u32>,
    is_output: bool,
    is_input: bool,
    /// device.id and card.profile.device: the card and the place on it, of a card's node.
    place: Option<(u64, u64)>,
    /// The loudest channel's gain, as the server keeps it (not yet on the controls' scale).
    gain: Option<f64>,
    is_muted: Option<bool>,
}

const NODE: &str = "PipeWire:Interface:Node";
const METADATA: &str = "PipeWire:Interface:Metadata";
const DEVICE: &str = "PipeWire:Interface:Device";

impl Model {
    /// Takes one object of the monitor's. An object with `"info": null` is gone; another replaces
    /// what it names (a node's props, its Props parameter; a metadata entry by subject and key)
    /// and keeps the rest, so that a change that names only what changed is read right too.
    pub fn apply(&mut self, object: Json) {
        let Json::Object(o) = object else { return };
        let Some(id) = o.get("id").and_then(Json::as_u64) else { return };
        if matches!(o.get("info"), Some(Json::Null)) {
            self.nodes.remove(&id);
            self.cards.remove(&id);
            if self.defaults.as_ref().is_some_and(|(d, _)| *d == id) {
                self.defaults = None;
            }
            return;
        }
        let is_default_id = self.defaults.as_ref().is_some_and(|(d, _)| *d == id);
        let kind = match o.get("type").and_then(Json::as_str) {
            Some(t) => t,
            // An update that names no type: one of ours, by its id, or nothing kept.
            None if self.nodes.contains_key(&id) => NODE,
            None if is_default_id => METADATA,
            None if self.cards.contains_key(&id) => DEVICE,
            None => return,
        };
        match kind {
            NODE => self.apply_node(id, &o),
            METADATA => self.apply_metadata(id, &o, is_default_id),
            DEVICE => self.apply_card(id, &o),
            _ => {}
        }
    }

    fn apply_node(&mut self, id: u64, o: &Map<String, Json>) {
        if !self.nodes.contains_key(&id) && self.nodes.len() >= MAX_NODES {
            if !self.is_incomplete {
                eprintln!("kit-system: sound: more than {MAX_NODES} nodes; the others are not kept");
            }
            self.is_incomplete = true;
            return;
        }
        let node = self.nodes.entry(id).or_default();
        let Some(Json::Object(info)) = o.get("info") else { return };
        if let Some(props) = info.get("props") {
            node.names = ["node.description", "node.nick", "node.name"]
                .map(|k| props.get(k).and_then(Json::as_str).map(|s| s.chars().take(MAX_KEPT_NAME).collect()));
            node.kind = props.get("rouge.sound.kind").and_then(Json::as_str).and_then(|s| clean(s, MAX_KIND));
            node.number = props.get("rouge.sound.number").and_then(whole_number);
            let class = props.get("media.class").and_then(Json::as_str);
            node.is_output = matches!(class, Some("Audio/Sink" | "Audio/Duplex"));
            node.is_input = matches!(class, Some("Audio/Source" | "Audio/Source/Virtual" | "Audio/Duplex"));
            let number = |k| props.get(k).and_then(whole_number).map(u64::from);
            node.place = number("device.id").zip(number("card.profile.device"));
        }
        if let Some(Json::Array(ps)) = info.get("params").and_then(|p| p.get("Props")) {
            let channel = ps.iter().find(|p| p.get("channelVolumes").is_some());
            node.gain = channel
                .and_then(|p| p.get("channelVolumes")).and_then(Json::as_array)
                .and_then(|vs| vs.iter().filter_map(Json::as_f64).filter(|v| v.is_finite() && *v >= 0.0).reduce(f64::max));
            node.is_muted = channel.and_then(|p| p.get("mute")).and_then(Json::as_bool);
        }
    }

    /// A card's routes and number: a plug that comes or goes changes the routes and leaves the node
    /// as it was. A change that names no routes keeps what was known.
    fn apply_card(&mut self, id: u64, o: &Map<String, Json>) {
        let info = o.get("info");
        let params = info.and_then(|i| i.get("params"));
        let routes = |name: &str| params.and_then(|p| p.get(name)).and_then(Json::as_array);
        let (all, in_use) = (routes("EnumRoute"), routes("Route"));
        let props = info.and_then(|i| i.get("props"));
        let number = props.and_then(|p| p.get("api.alsa.card")).and_then(whole_number);
        let is_bluetooth = props.and_then(|p| p.get("device.api")).and_then(Json::as_str) == Some("bluez5");
        if all.is_none() && in_use.is_none() && number.is_none() && !is_bluetooth {
            return;
        }
        if !self.cards.contains_key(&id) && self.cards.len() >= MAX_CARDS {
            return;
        }
        let card = self.cards.entry(id).or_default();
        card.is_bluetooth |= is_bluetooth;
        if let Some(number) = number.filter(|&n| card.curve.is_none_or(|(known, _)| known != n)) {
            card.curve = Some((number, card_curve(number)));
        }
        if let Some(routes) = all {
            card.empty.clear();
            for route in routes {
                // "unknown" is what a built-in speaker says: only "no" is nothing connected.
                let is_empty = route.get("available").and_then(Json::as_str) == Some("no");
                let Some(Json::Array(devices)) = route.get("devices") else { continue };
                for place in devices.iter().filter_map(Json::as_u64) {
                    if card.empty.len() < MAX_PLACES || card.empty.contains_key(&place) {
                        *card.empty.entry(place).or_insert(true) &= is_empty;
                    }
                }
            }
        }
        if let Some(routes) = in_use {
            card.in_use.clear();
            for route in routes.iter().take(MAX_PLACES) {
                let is_output = route.get("direction").and_then(Json::as_str) == Some("Output");
                let Some(place) = route.get("device").and_then(Json::as_u64).filter(|_| is_output) else { continue };
                // The route's words are a list of its count, then each name and its value.
                let words = route.get("info").and_then(Json::as_array);
                let hardware = words.and_then(|w| w.windows(2).find(|w| w[0] == "route.hw-volume")).map(|w| w[1] == "true");
                let has_step = route.get("props").is_some_and(|p| p.get("volumeStep").is_some());
                card.in_use.insert(place, (hardware, has_step));
            }
        }
    }

    /// Whether the node's socket has nothing connected: it has routes, and each says so.
    fn is_empty_socket(&self, node: &Node) -> bool {
        node.place.is_some_and(|(card, place)| self.cards.get(&card).and_then(|c| c.empty.get(&place)) == Some(&true))
    }

    /// What the node's positions mean. A card's range is taken unless its route in use says that the
    /// card's control does not do the volume, so that nothing moves when the route is heard after the
    /// node. Over Bluetooth the headset's own volume (a route with a step, and none heard yet) keeps
    /// the cube; a volume made in software there has the curve.
    fn curve(&self, node: &Node) -> Curve {
        let Some((card, place)) = node.place.and_then(|(card, place)| Some((self.cards.get(&card)?, place))) else {
            return Curve::default();
        };
        let route = card.in_use.get(&place);
        if card.is_bluetooth {
            return if route.is_none_or(|&(_, has_step)| has_step) { Curve::Cube } else { Curve::default() };
        }
        match route {
            Some((Some(false), _)) => Curve::default(),
            _ => card.curve.map_or_else(Curve::default, |(_, curve)| curve),
        }
    }

    /// The default output's.
    fn output_curve(&self) -> Curve {
        self.output().map_or_else(Curve::default, |(_, node)| self.curve(node))
    }

    fn apply_metadata(&mut self, id: u64, o: &Map<String, Json>, is_default_id: bool) {
        let name = o.get("props").and_then(|p| p.get("metadata.name")).and_then(Json::as_str);
        if is_default_id {
            if name.is_some_and(|n| n != "default") {
                self.defaults = None;
                return;
            }
        } else if name == Some("default") {
            self.defaults = Some((id, [None, None]));
        } else {
            // Another metadata (settings, routes): nothing of it is read.
            return;
        }
        let Some((_, defaults)) = self.defaults.as_mut() else { return };
        let Some(Json::Array(entries)) = o.get("metadata") else { return };
        for e in entries {
            let which = match e.get("key").and_then(Json::as_str) {
                Some("default.audio.sink") => 0,
                Some("default.audio.source") => 1,
                _ => continue,
            };
            if e.get("subject").and_then(Json::as_u64) != Some(0) {
                continue;
            }
            // Its value is JSON, as an object or as a string that holds one; none clears it.
            let value = match e.get("value") {
                Some(Json::String(s)) => serde_json::from_str::<Json>(s).ok(),
                Some(Json::Null) | None => None,
                Some(v) => Some(v.clone()),
            };
            defaults[which] = value.and_then(|v| v.get("name").and_then(Json::as_str).map(|s| s.chars().take(MAX_KEPT_NAME).collect()));
        }
    }

    fn output(&self) -> Option<(u64, &Node)> {
        let name = self.defaults.as_ref()?.1[0].as_deref()?;
        self.nodes.iter().find(|(_, n)| n.names[2].as_deref() == Some(name)).map(|(id, n)| (*id, n))
    }

    /// The default output's node id, an integer of the server's.
    pub fn output_node(&self) -> Option<u64> {
        self.output().map(|(id, _)| id)
    }

    /// The source's line now.
    pub fn line(&self) -> Json {
        let Some((_, default)) = &self.defaults else {
            // The server answers, but no session manager has said which output is the default.
            return json!({ "source": SOURCE, "state": "noService" });
        };
        let Some((_, node)) = self.output() else {
            if default[0].is_some() && self.is_incomplete {
                // The default output may be one of the nodes not kept.
                return json!({ "source": SOURCE, "state": "unknown" });
            }
            return json!({ "source": SOURCE, "state": "value", "value": {
                "isPresent": false, "name": null, "kind": null, "number": null, "volume": null, "isMuted": null
            } });
        };
        let name = shown_name(node);
        // The server keeps each channel's gain; the controls show its position on the output's curve.
        let curve = self.curve(node);
        let volume = node.gain.map(|v| (curve.position(v) * 1000.0).round() / 1000.0);
        json!({ "source": SOURCE, "state": "value", "value": {
            "isPresent": true, "name": name, "kind": node.kind, "number": node.number, "volume": volume, "isMuted": node.is_muted
        } })
    }

    /// The outputs, or the inputs, in the order of their ids: those that can be chosen, or those
    /// whose socket has nothing connected. The server's stand-in output for a computer with none
    /// ("auto_null") is no device. The default is never among the empty, so that the person sees
    /// where sound goes.
    fn devices(&self, is_output: bool, is_connected: bool) -> Vec<(u64, &Node)> {
        let default = self.defaults.as_ref().and_then(|(_, d)| d[usize::from(!is_output)].as_deref());
        let mut found: Vec<(u64, &Node)> = self.nodes.iter()
            .filter(|(_, n)| if is_output { n.is_output } else { n.is_input })
            .filter(|(_, n)| n.names[2].as_deref() != Some("auto_null"))
            .filter(|(_, n)| is_connected == (!self.is_empty_socket(n) || (default.is_some() && n.names[2].as_deref() == default)))
            .map(|(id, n)| (*id, n))
            .collect();
        found.sort_unstable_by_key(|(id, _)| *id);
        found
    }

    /// The line of `sound.devices` now.
    pub fn devices_line(&self) -> Json {
        let Some((_, defaults)) = &self.defaults else {
            return json!({ "source": DEVICES, "state": "noService" });
        };
        let list = |is_output: bool, is_connected: bool| {
            let default = defaults[usize::from(!is_output)].as_deref();
            let row = |(id, n): (u64, &Node)| {
                let is_default = default.is_some() && n.names[2].as_deref() == default;
                json!({ "id": id, "name": shown_name(n), "kind": n.kind, "number": n.number, "isDefault": is_default })
            };
            self.devices(is_output, is_connected).into_iter().map(row).collect::<Vec<_>>()
        };
        json!({ "source": DEVICES, "state": "value", "value": {
            "outputs": list(true, true), "inputs": list(false, true),
            "disconnectedOutputs": list(true, false), "disconnectedInputs": list(false, false),
        } })
    }
}

/// A device's name as it is shown. It comes from hardware or from any local program, so it is cleaned
/// as a player's text is (`player::clean`). The first of the node's names with something left.
fn shown_name(node: &Node) -> Option<String> {
    node.names.iter().flatten().find_map(|s| clean(s, MAX_NAME))
}

/// A property that is a whole number: the monitor writes a text that reads as one as a number.
fn whole_number(value: &Json) -> Option<u32> {
    match value {
        Json::String(s) => s.parse().ok(),
        v => v.as_u64().and_then(|n| n.try_into().ok()),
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

    fn card_of(api: &str, routes: Json) -> Json {
        json!({ "id": 50, "type": "PipeWire:Interface:Device", "info": {
            "props": { "device.api": api, "api.alsa.card": 7 }, "params": { "Route": routes } } })
    }

    fn placed(id: u64, name: &str, gain: f64, place: u64) -> Json {
        let mut node = node(id, name, gain, false);
        node["info"]["props"]["device.id"] = json!(50);
        node["info"]["props"]["card.profile.device"] = json!(place);
        node
    }

    #[test]
    fn each_output_has_its_curve() {
        let alsa = |direction: &str, device: u64, hardware: &str| json!([{ "direction": direction, "device": device, "info": [2, "route.hw-mute", "true", "route.hw-volume", hardware] }]);
        let bluetooth = |step: bool| json!([{ "direction": "Output", "device": 3, "props": if step { json!({ "volumeStep": 0.0078125 }) } else { json!({ "mute": false }) } }]);
        let (card, mac, cube) = (Curve::Mac(45.0), Curve::default(), Curve::Cube);
        for (api, routes, curve) in [
            ("alsa", alsa("Output", 3, "true"), card),
            // Not heard yet, or of another place or direction: the card's, which it nearly always is.
            ("alsa", json!([]), card),
            ("alsa", alsa("Output", 4, "false"), card),
            ("alsa", alsa("Input", 3, "false"), card),
            // Software volume: the card's control has no part in it.
            ("alsa", alsa("Output", 3, "false"), mac),
            ("bluez5", bluetooth(true), cube),
            ("bluez5", json!([]), cube),
            ("bluez5", bluetooth(false), mac),
        ] {
            let mut m = Model::default();
            m.apply(defaults("speakers"));
            m.apply(card_of(api, routes.clone()));
            // (The card of the checks is read from a file in the real run, here given.)
            m.cards.get_mut(&50).unwrap().curve = Some((7, card));
            m.apply(placed(41, "speakers", 0.064, 3));
            let want = (curve.position(0.064) * 1000.0).round() / 1000.0;
            assert_eq!(m.line()["value"]["volume"], json!(want), "{api} {routes}");
            assert_eq!(m.output_curve(), curve, "{api} {routes}");
        }
        // The same gain at 40 % of today: 22 % on 45 dB, 39 % where the range is not known.
        assert_eq!([card, mac, cube].map(|c| (c.position(0.064) * 100.0).round()), [22.0, 39.0, 40.0]);
        assert_eq!([tool_volume(card, 0.25), tool_volume(mac, 0.0), tool_volume(cube, 0.25)], ["0.421697", "0.000000", "0.250"]);
        // No card: a socket made in software.
        let mut m = Model::default();
        m.apply(defaults("speakers"));
        m.apply(node(41, "speakers", 0.064, false));
        assert_eq!(m.output_curve(), mac);
    }

    #[test]
    fn a_card_answer_is_read_from_its_record() {
        let card = Recorded(json!({ "controls": [[3, "PCM Playback Volume"]], "tlv": { "3": [4, 8, -4500, 0] } }));
        assert_eq!(loudness::range_of(&card), Some(45.0));
        assert_eq!(loudness::range_of(&Recorded(json!({ "controls": [[3, "PCM Playback Volume"]] }))), None);
    }

    #[test]
    fn the_default_output() {
        let mut m = Model::default();
        m.apply(defaults("speakers"));
        m.apply(node(40, "headphones", 1.0, false));
        m.apply(node(41, "speakers", 0.064, false));
        assert_eq!(m.line()["value"], json!({ "isPresent": true, "name": "speakers output", "kind": null, "number": null, "volume": 0.389, "isMuted": false }));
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
        assert_eq!(m.line()["value"], json!({ "isPresent": true, "name": "speakers output", "kind": null, "number": null, "volume": 0.512, "isMuted": true }));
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
        assert_eq!(m.line()["value"], json!({ "isPresent": true, "name": "speakers", "kind": null, "number": null, "volume": null, "isMuted": null }));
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
        assert!(m.nodes.is_empty() && m.defaults.is_none());
    }

    #[test]
    fn only_what_the_source_reads_is_kept() {
        let mut m = Model::default();
        m.apply(json!({ "id": 50, "type": "PipeWire:Interface:Client", "info": { "props": { "x": "y".repeat(1000) } } }));
        m.apply(json!({ "id": 51, "type": "PipeWire:Interface:Metadata", "props": { "metadata.name": "settings" },
                        "metadata": [ { "subject": 0, "key": "clock.rate", "value": 48000 } ] }));
        m.apply(json!({ "id": 51, "metadata": [ { "subject": 0, "key": "default.audio.sink", "value": { "name": "x" } } ] }));
        assert!(m.nodes.is_empty() && m.defaults.is_none());
        m.apply(defaults("speakers"));
        m.apply(json!({ "id": 33, "metadata": [ { "subject": 7, "key": "default.audio.sink", "value": { "name": "other" } },
                                                { "subject": 0, "key": "something.else", "value": "x" } ] }));
        assert_eq!(m.defaults, Some((33, [Some("speakers".into()), None])));
        // A node's many channels are one gain.
        m.apply(json!({ "id": 41, "type": "PipeWire:Interface:Node", "info": { "props": { "node.name": "speakers" },
                        "params": { "Props": [ { "channelVolumes": vec![0.001; 4096].into_iter().chain([0.125]).collect::<Vec<_>>() } ] } } }));
        assert_eq!(m.nodes[&41].gain, Some(0.125));
        assert_eq!(m.line()["value"]["volume"], json!(0.512));
    }

    #[test]
    fn past_the_cap_a_missing_default_is_unknown() {
        let mut m = Model::default();
        m.apply(defaults("speakers"));
        m.apply(node(1, "speakers", 1.0, false));
        // Ids apart from the metadata's (33): the server numbers all its objects in one series.
        for id in 1000..(1000 + MAX_NODES as u64 + 10) {
            m.apply(node(id, &format!("flood-{id}"), 1.0, false));
        }
        assert_eq!(m.nodes.len(), MAX_NODES);
        // The default is among those kept: its value.
        assert_eq!(m.line()["value"]["name"], json!("speakers output"));
        // The default names one that was not kept: not known, rather than no output.
        m.apply(json!({ "id": 33, "metadata": [ { "subject": 0, "key": "default.audio.sink", "value": { "name": format!("flood-{}", 1000 + MAX_NODES + 5) } } ] }));
        assert_eq!(m.line(), json!({ "source": SOURCE, "state": "unknown" }));
        // A node gone makes room again for a new one, but the missing ones stay unknown.
        m.apply(json!({ "id": 1000, "info": null }));
        m.apply(node(9999, "late", 1.0, false));
        assert!(m.nodes.contains_key(&9999));
        assert_eq!(m.line()["state"], json!("unknown"));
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

    fn source(id: u64, name: &str) -> Json {
        json!({ "id": id, "type": "PipeWire:Interface:Node", "info": { "props": { "node.name": name, "node.description": name, "media.class": "Audio/Source" } } })
    }

    fn both(sink: &str, source: &str) -> Json {
        json!({ "id": 33, "type": "PipeWire:Interface:Metadata", "props": { "metadata.name": "default" },
                "metadata": [ { "subject": 0, "key": "default.audio.sink", "value": { "name": sink } },
                              { "subject": 0, "key": "default.audio.source", "value": { "name": source } } ] })
    }

    #[test]
    fn the_devices_there_are_and_the_one_of_each_in_use() {
        let mut m = Model::default();
        assert_eq!(m.devices_line(), json!({ "source": DEVICES, "state": "noService" }));
        m.apply(both("speakers", "webcam"));
        m.apply(node(50, "headphones", 1.0, false));
        m.apply(node(41, "speakers", 1.0, false));
        m.apply(node(12, "auto_null", 1.0, false));
        m.apply(source(60, "webcam"));
        m.apply(source(55, "mic"));
        // An app's stream is no device.
        m.apply(json!({ "id": 70, "type": "PipeWire:Interface:Node", "info": { "props": { "node.name": "player", "media.class": "Stream/Output/Audio" } } }));
        assert_eq!(m.devices_line()["value"], json!({
            "outputs": [ { "id": 41, "name": "speakers output", "kind": null, "number": null, "isDefault": true },
                         { "id": 50, "name": "headphones output", "kind": null, "number": null, "isDefault": false } ],
            "inputs": [ { "id": 55, "name": "mic", "kind": null, "number": null, "isDefault": false },
                        { "id": 60, "name": "webcam", "kind": null, "number": null, "isDefault": true } ],
            "disconnectedOutputs": [], "disconnectedInputs": [],
        }));
        m.apply(json!({ "id": 60, "info": null }));
        assert_eq!(m.devices_line()["value"]["inputs"], json!([ { "id": 55, "name": "mic", "kind": null, "number": null, "isDefault": false } ]));
    }

    /// A node of card 50 at `place`, and the card with a route (`devices`, `available`) each, in
    /// the shape pw-dump writes them (written by hand, not recorded from hardware).
    fn at(id: u64, name: &str, class: &str, place: u64) -> Json {
        json!({ "id": id, "type": "PipeWire:Interface:Node",
                "info": { "props": { "node.name": name, "media.class": class, "device.id": 50, "card.profile.device": place } } })
    }

    fn card(routes: &[(u64, &str)]) -> Json {
        let routes: Vec<Json> = routes.iter().enumerate()
            .map(|(index, (place, available))| json!({ "index": index, "available": available, "profiles": [1], "devices": [place] }))
            .collect();
        json!({ "id": 50, "type": "PipeWire:Interface:Device",
                "info": { "change-mask": ["params"], "props": { "device.api": "alsa" }, "params": { "EnumRoute": routes } } })
    }

    fn ids(m: &Model, list: &str) -> Vec<u64> {
        m.devices_line()["value"][list].as_array().unwrap().iter().map(|d| d["id"].as_u64().unwrap()).collect()
    }

    /// The ids of `list` and of its list of the disconnected.
    fn moved(m: &Model, list: &str) -> (Vec<u64>, Vec<u64>) {
        (ids(m, list), ids(m, if list == "outputs" { "disconnectedOutputs" } else { "disconnectedInputs" }))
    }

    #[test]
    fn an_empty_socket_is_named_apart_and_keeps_its_number() {
        let mut m = Model::default();
        m.apply(both("speakers", "mic"));
        m.apply(at(1, "speakers", "Audio/Sink", 1));
        for (id, place, number) in [(2, 8, Json::Null), (3, 9, json!(2))] {
            m.apply(json!({ "id": id, "type": "PipeWire:Interface:Node", "info": { "props": { "node.name": format!("screen-{id}"),
                "node.description": "Screen", "media.class": "Audio/Sink", "device.id": 50, "card.profile.device": place,
                "rouge.sound.kind": "screen", "rouge.sound.number": number } } }));
        }
        m.apply(at(4, "socket", "Audio/Source", 2));
        let row = |id: u64, number: Json| json!({ "id": id, "name": "Screen", "kind": "screen", "number": number, "isDefault": false });
        for (first, listed, apart) in [("no", vec![1, 3], vec![2]), ("yes", vec![1, 2, 3], vec![]), ("no", vec![1, 3], vec![2])] {
            m.apply(card(&[(8, first), (9, "yes"), (2, first)]));
            assert_eq!(moved(&m, "outputs"), (listed, apart), "{first}");
            assert_eq!(moved(&m, "inputs"), if first == "no" { (vec![], vec![4]) } else { (vec![4], vec![]) }, "{first}");
            // The empty one reads as it does connected, and the other screen is the second still.
            let value = m.devices_line()["value"].clone();
            let screen = |id: u64| ["outputs", "disconnectedOutputs"].iter()
                .flat_map(|list| value[list].as_array().unwrap().clone()).find(|d| d["id"] == json!(id)).unwrap();
            assert_eq!((screen(2), screen(3)), (row(2, Json::Null), row(3, json!(2))), "{first}");
        }
        // One that is apart cannot be chosen.
        for value in [r#"{"output":2}"#, r#"{"input":4}"#] {
            let line = format!(r#"{{"write":"sound.devices","id":1,"value":{value}}}"#);
            assert_eq!(parse_write(line.as_bytes(), &m), Err((DEVICES, Some(1), json!({ "result": "unavailable" }))), "{value}");
        }
    }

    #[test]
    fn a_screen_is_listed_while_something_is_connected() {
        let mut m = Model::default();
        m.apply(both("speakers", "mic"));
        m.apply(at(1, "speakers", "Audio/Sink", 1));
        m.apply(at(2, "screen", "Audio/Sink", 8));
        // No card yet: nothing says that the socket is empty.
        assert_eq!(ids(&m, "outputs"), [1, 2]);
        for (available, listed) in [("no", vec![1]), ("yes", vec![1, 2]), ("no", vec![1])] {
            m.apply(card(&[(1, "unknown"), (8, available)]));
            assert_eq!(ids(&m, "outputs"), listed, "{available}");
        }
        // What is not listed is not there to be chosen.
        let write = br#"{"write":"sound.devices","id":1,"value":{"output":2}}"#;
        assert_eq!(parse_write(write, &m), Err((DEVICES, Some(1), json!({ "result": "unavailable" }))));
        // A change that names no routes keeps them.
        m.apply(json!({ "id": 50, "info": { "change-mask": ["props"], "props": { "device.api": "alsa" } } }));
        assert_eq!(ids(&m, "outputs"), [1]);
        // One route of two says no: listed. A place no route names: listed.
        m.apply(card(&[(8, "no"), (8, "unknown")]));
        assert_eq!(ids(&m, "outputs"), [1, 2]);
        m.apply(card(&[(8, "no"), (8, "no"), (3, "no")]));
        assert_eq!(ids(&m, "outputs"), [1]);
        // The card gone, nothing is known of its sockets.
        m.apply(json!({ "id": 50, "info": null }));
        assert_eq!(ids(&m, "outputs"), [1, 2]);
    }

    #[test]
    fn the_default_stays_and_inputs_are_read_alike() {
        let mut m = Model::default();
        m.apply(card(&[(1, "unknown"), (8, "no"), (2, "no")]));
        m.apply(at(1, "speakers", "Audio/Sink", 1));
        m.apply(at(2, "screen", "Audio/Sink", 8));
        m.apply(at(3, "mic", "Audio/Source", 0));
        m.apply(at(4, "socket", "Audio/Source", 2));
        m.apply(both("screen", "mic"));
        assert_eq!((moved(&m, "outputs"), moved(&m, "inputs")), ((vec![1, 2], vec![]), (vec![3], vec![4])));
        m.apply(both("speakers", "socket"));
        assert_eq!((moved(&m, "outputs"), moved(&m, "inputs")), ((vec![1], vec![2]), (vec![3, 4], vec![])));
    }

    #[test]
    fn a_sockets_kind_and_number() {
        let mut m = Model::default();
        m.apply(defaults("sink-2"));
        let long = "k".repeat(500);
        let cases = [
            (json!("headphones"), Json::Null, json!("headphones"), Json::Null),
            // A text on the server; the monitor writes one that reads as a number as a number.
            (json!("headphones"), json!(2), json!("headphones"), json!(2)),
            (json!("headphones"), json!("3"), json!("headphones"), json!(3)),
            // A thing with a name of its own, the second of that name.
            (Json::Null, json!(2), Json::Null, json!(2)),
            // Any program can make a node: no other value is a kind or a number.
            (json!(7), json!("two"), Json::Null, Json::Null),
            (json!("\n"), json!(-2), Json::Null, Json::Null),
            (json!(long), json!(1.5), json!("k".repeat(MAX_KIND)), Json::Null),
            (json!({}), json!(1u64 << 40), Json::Null, Json::Null),
        ];
        for (id, (kind, number, _, _)) in cases.iter().enumerate() {
            m.apply(json!({ "id": id + 1, "type": "PipeWire:Interface:Node", "info": { "props": {
                "node.name": format!("sink-{}", id + 1), "media.class": "Audio/Sink", "rouge.sound.kind": kind, "rouge.sound.number": number } } }));
        }
        let outputs = m.devices_line()["value"]["outputs"].clone();
        for (n, (_, _, kind, number)) in cases.iter().enumerate() {
            assert_eq!((&outputs[n]["kind"], &outputs[n]["number"]), (kind, number), "case {n}");
        }
        // The output in use, and a change that names neither.
        m.apply(json!({ "id": 2, "info": { "params": { "Props": [ { "mute": true, "channelVolumes": [1.0] } ] } } }));
        assert_eq!(m.line()["value"], json!({ "isPresent": true, "name": "sink-2", "kind": "headphones", "number": 2, "volume": 1.0, "isMuted": true }));
    }

    #[test]
    fn a_name_from_hardware_is_cleaned_and_bounded() {
        let mut m = Model::default();
        m.apply(defaults("x"));
        let long = "n".repeat(5000);
        for (id, description) in [(1, "Desk\n\u{1b}[31m\u{61c}\u{202e}Speakers\t"), (2, long.as_str()), (3, "\u{0}\u{7}")] {
            m.apply(json!({ "id": id, "type": "PipeWire:Interface:Node",
                            "info": { "props": { "node.name": format!("sink-{id}"), "node.description": description, "media.class": "Audio/Sink" } } }));
        }
        let outputs = m.devices_line()["value"]["outputs"].clone();
        assert_eq!(outputs[0]["name"], json!("Desk  [31mSpeakers"));
        assert_eq!(outputs[1]["name"].as_str().map(|s| s.len()), Some(MAX_NAME));
        // Nothing left of a name: the next one of the node's.
        assert_eq!(outputs[2]["name"], json!("sink-3"));
    }

    #[test]
    fn writes_are_checked_before_any_tool() {
        let mut m = Model::default();
        m.apply(defaults("speakers"));
        m.apply(node(41, "speakers", 0.064, false));
        let w = |s: &str| parse_write(s.as_bytes(), &m);
        assert_eq!(w(r#"{"write":"sound.output","id":1,"value":{"volume":0.25}}"#), Ok((1, Kind::Volume, vec!["set-volume".into(), "41".into(), "0.295688".into()])));
        assert_eq!(w(r#"{"write":"sound.output","id":2,"value":{"isMuted":true}}"#), Ok((2, Kind::Mute, vec!["set-mute".into(), "41".into(), "1".into()])));
        assert_eq!(w(r#"{"write":"sound.devices","id":6,"value":{"output":41}}"#), Ok((6, Kind::Output, vec!["set-default".into(), "41".into()])));
        // An output is no input, and a number that names no device reaches no tool.
        for gone in [r#"{"input":41}"#, r#"{"output":33}"#, r#"{"output":99}"#] {
            let line = format!(r#"{{"write":"sound.devices","id":7,"value":{gone}}}"#);
            assert_eq!(w(&line), Err((DEVICES, Some(7), json!({ "result": "unavailable" }))), "{gone}");
        }
        for bad in [r#"{"output":"41"}"#, r#"{"output":-1}"#, r#"{"output":41.5}"#, r#"{"volume":0.5}"#, r#"{"output":41,"input":41}"#] {
            let line = format!(r#"{{"write":"sound.devices","id":8,"value":{bad}}}"#);
            assert_eq!(w(&line), Err((DEVICES, Some(8), json!({ "result": "invalid" }))), "{bad}");
        }
        for bad in [
            r#"{"write":"sound.output","id":3,"value":{"volume":1.5}}"#,
            r#"{"write":"sound.output","id":3,"value":{"volume":-0.1}}"#,
            r#"{"write":"sound.output","id":3,"value":{"volume":"0.5; rm -rf /"}}"#,
            r#"{"write":"sound.output","id":3,"value":{"volume":0.5,"isMuted":true}}"#,
            r#"{"write":"sound.output","id":3,"value":{"isMuted":"yes"}}"#,
            r#"{"write":"sound.output","id":3,"value":{}}"#,
            r#"{"write":"power.battery","id":3,"value":{"volume":0.5}}"#,
        ] {
            assert_eq!(w(bad), Err((SOURCE, Some(3), json!({ "result": "invalid" }))), "{bad}");
        }
        assert_eq!(w("not json"), Err((SOURCE, None, json!({ "result": "invalid" }))));
        assert_eq!(w(r#"{"write":"sound.output","id":-4,"value":{"volume":0.5}}"#), Err((SOURCE, None, json!({ "result": "invalid" }))));
        let empty = Model::default();
        assert_eq!(parse_write(br#"{"write":"sound.output","id":5,"value":{"volume":0.5}}"#, &empty), Err((SOURCE, Some(5), json!({ "result": "unavailable" }))));
    }
}
