//! `kit-system-fake-player NAME`: a stand-in media player, for the checks only.
//!
//! On the bus at DBUS_SESSION_BUS_ADDRESS (a private bus the check starts), it takes the name
//! `org.mpris.MediaPlayer2.NAME` and answers what `kit-system player` reads and calls: the media
//! player interface's root (`Identity`) and player (`PlaybackStatus`, `Metadata`, the `Can`
//! properties; `Play`, `Pause`, `Next`, `Previous`, `SetPosition`), with the change signal a real player sends.
//! Each player is a process of its own, so that a check can stop one (a player that never
//! answers) with SIGSTOP.
//!
//! Its standard input takes one line of JSON a change:
//! `{"status":"Playing","title":"A","artist":["B"],"identity":"C","canGoNext":false}`;
//! `{"refuse":"words"}` makes its methods fail with those words, `{"refuse":null}` undoes it, and
//! `{"gone":"words"}` with an error that looks like the bus's for a player that has gone;
//! `{"flood":N}` changes its title N times, a millisecond apart, or with `"isPaced":false` as fast as
//! the bus takes them. Started with `--hold` (or after
//! `{"hold":true}`), it answers no read of its player's properties until `{"hold":false}`: a player
//! that never answers, from its first moment. Started with `--errors WORDS`, it answers every call,
//! reads included, with an error of those words, and takes no change. `quit`, or the end of the
//! input, ends it: the player goes from the bus. It prints `fake-player: ready` once it holds the name,
//! `fake-player: set` after each change, and `fake-player: called METHOD` for each call.
//!
//! Its track and where it is in it, which a real player does not signal as it moves:
//! `{"length":N}` (microseconds; `null` for a stream with none) is in its metadata as it is, lies
//! included: a number as its JSON says (whole, or with a fraction), `"NaN"`, `"Infinity"` and
//! `"-Infinity"` as such numbers, any other text as text. `{"rate":R}` is its rate, a number read
//! the same way (any lie but a number is 1).
//! `{"position":N}` moves it there and says nothing, as a player's clock does; `{"seek":N}` moves it
//! and says `Seeked`; `{"seeks":N}` seeks N times, a thousand a second, to 1 s and a millisecond
//! more each time (`fake-player: seeked` after). `{"hasPosition":false}` leaves its position out of
//! its answers. A new title, Next and Previous are a new track (its `mpris:trackid`), at 0.
//!
//! `SetPosition` moves it there and says `Seeked`, as the interface has it: nothing for a track that
//! is not the one it is at, nor past the end. It is called whatever `{"canSeek":false}` says.
//! `{"saySeeks":false}` has it move and say nothing.
//!
//! `{"artUrl":"file:///…"}` is its picture's address, any text (`null` for none), the track staying
//! the same. `{"track":N}` after a title makes its track the Nth, as when a song is played again.
//! `{"atRead":{"title":"B",…,"afterReads":N,"announceAfter":MS}}` changes its song (title, track and
//! address) as its metadata is next read, or after N reads more, and answers that read with the new
//! one; it says so on the bus MS later, or never with no `announceAfter`; with `"isOnce":true` that
//! one answer alone has it. `{"signalTrack":false}` leaves its track's id out of
//! what it says on the bus, and only there; `{"newAtEachRead":true}` makes it another song at each
//! read of its metadata, and says nothing of it.
//! `{"speakAtEachRead":true}` says its state on the bus during each read of it, before the answer;
//! `{"sayReads":true}` prints `fake-player: read` as each begins, held or not. `{"leave":true}`
//! gives its name back and takes it again at once, on the same connection. `{"release":["a.b"]}` gives
//! back these names of the namespace, and then `{"take":["a.c"]}` takes these beside those it has.
//! `{"bytes":N}` has it send an array of so many bytes for its title.
//! `"isSilent":true` in a change: nothing is said of it on the bus.
//! After `ready` it says `fake-player: is :1.42 PID`, its unique name and its process.
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use futures_lite::StreamExt;
use zbus::interface;
use zbus::message::Type as MessageType;
use zbus::names::BusName;
use zbus::zvariant::{ObjectPath, OwnedValue, Value};

const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const ROOT: &str = "org.mpris.MediaPlayer2";

#[derive(Clone, Debug)]
struct State {
    identity: String,
    status: String,
    title: Option<String>,
    /// An array of so many bytes in the title's place, if any.
    bytes: usize,
    artist: Option<Vec<String>>,
    can: [bool; 5],
    refusal: Option<String>,
    /// Refused with the bus's error for a player that has gone.
    is_refused_as_gone: bool,
    skips: u32,
    /// The track's count, its id's last part.
    track: u32,
    /// As its JSON said; `None`: a stream.
    length: Option<serde_json::Value>,
    art_url: Option<String>,
    /// The change to make as its metadata is read, and the reads there are before that one.
    at_read: Option<(serde_json::Value, u64)>,
    has_position: bool,
    is_track_unsaid: bool,
    is_seek_unsaid: bool,
    is_new_at_each_read: bool,
    is_speaking_at_each_read: bool,
    is_saying_reads: bool,
    rate: serde_json::Value,
    /// Where it was, in microseconds, and when.
    position: i64,
    since: Instant,
}

const CAN: [&str; 5] = ["CanPlay", "CanPause", "CanGoNext", "CanGoPrevious", "CanSeek"];

impl State {
    fn metadata(&self) -> HashMap<String, OwnedValue> {
        let mut m = HashMap::new();
        if let Some(t) = &self.title {
            m.insert("xesam:title".to_string(), OwnedValue::try_from(Value::from(t.clone())).unwrap());
        }
        if self.bytes > 0 {
            m.insert("xesam:title".to_string(), OwnedValue::try_from(Value::from(vec![7u8; self.bytes])).unwrap());
        }
        if let Some(a) = &self.artist {
            m.insert("xesam:artist".to_string(), OwnedValue::try_from(Value::from(a.clone())).unwrap());
        }
        let id = ObjectPath::try_from(self.track_id()).unwrap();
        m.insert("mpris:trackid".to_string(), OwnedValue::try_from(Value::from(id)).unwrap());
        if let Some(v) = self.length.as_ref().and_then(as_value) {
            m.insert("mpris:length".to_string(), OwnedValue::try_from(v).unwrap());
        }
        if let Some(a) = &self.art_url {
            m.insert("mpris:artUrl".to_string(), OwnedValue::try_from(Value::from(a.clone())).unwrap());
        }
        m
    }

    fn track_id(&self) -> String {
        format!("/org/mpris/MediaPlayer2/Track/{}", self.track)
    }

    fn rate(&self) -> f64 {
        match as_value(&self.rate) {
            Some(Value::F64(r)) => r,
            Some(Value::I64(r)) => r as f64,
            Some(Value::U64(r)) => r as f64,
            _ => 1.0,
        }
    }

    /// Where it is now: moving while it plays, at its rate (one past 0 to 100, a lie, moves it as 1).
    fn position_now(&self) -> i64 {
        if self.status != "Playing" {
            return self.position;
        }
        let rate = Some(self.rate()).filter(|r| (0.0..=100.0).contains(r)).unwrap_or(1.0);
        self.position.saturating_add((self.since.elapsed().as_micros() as f64 * rate) as i64)
    }

    /// Before a change of state or rate: where it is now becomes where it was.
    fn settle(&mut self) {
        self.position = self.position_now();
        self.since = Instant::now();
    }

    fn set_song(&mut self, change: &serde_json::Value) {
        if let Some(v) = change.get("title") {
            self.title = v.as_str().map(str::to_string);
            self.new_track();
        }
        if let Some(n) = change.get("track").and_then(|v| v.as_u64()) {
            self.track = n as u32;
        }
        if let Some(v) = change.get("artUrl") {
            self.art_url = v.as_str().map(str::to_string);
        }
    }

    fn new_track(&mut self) {
        self.track += 1;
        self.position = 0;
        self.since = Instant::now();
    }

    /// What it says on the bus at a change.
    fn player_props(&self) -> HashMap<&'static str, Value<'static>> {
        let mut metadata = self.metadata();
        if self.is_track_unsaid {
            metadata.remove("mpris:trackid");
        }
        let mut p = HashMap::from([
            ("PlaybackStatus", Value::from(self.status.clone())),
            ("Metadata", Value::from(metadata)),
            ("CanControl", Value::from(true)),
            ("Rate", Value::from(self.rate())),
        ]);
        for (k, v) in CAN.iter().zip(self.can) {
            p.insert(k, Value::from(v));
        }
        p
    }
}

/// The state, the way to the loop (`None` says a call changed the state), and the hold on reads.
struct Player(Arc<Mutex<State>>, tokio::sync::mpsc::UnboundedSender<Option<String>>, tokio::sync::watch::Receiver<bool>);

impl Player {
    fn call(&self, method: &str, change: impl FnOnce(&mut State)) -> zbus::fdo::Result<()> {
        say(&format!("fake-player: called {method}"));
        let mut s = self.0.lock().unwrap();
        if let Some(words) = &s.refusal {
            let error = if s.is_refused_as_gone { zbus::fdo::Error::NoReply } else { zbus::fdo::Error::Failed };
            return Err(error(words.clone()));
        }
        change(&mut s);
        Ok(())
    }

    /// A call that changes its state, which it says on the bus.
    fn call_and_say(&self, method: &str, change: impl FnOnce(&mut State)) -> zbus::fdo::Result<()> {
        self.call(method, change)?;
        let _ = self.1.send(None);
        Ok(())
    }
}

#[interface(name = "org.mpris.MediaPlayer2.Player")]
impl Player {
    fn play(&self) -> zbus::fdo::Result<()> {
        self.call_and_say("Play", |s| {
            s.settle();
            s.status = "Playing".into();
        })
    }
    fn pause(&self) -> zbus::fdo::Result<()> {
        self.call_and_say("Pause", |s| {
            s.settle();
            s.status = "Paused".into();
        })
    }
    fn next(&self) -> zbus::fdo::Result<()> {
        self.call_and_say("Next", |s| {
            s.skips += 1;
            s.title = Some(format!("next {}", s.skips));
            s.new_track();
        })
    }
    fn previous(&self) -> zbus::fdo::Result<()> {
        self.call_and_say("Previous", |s| {
            s.skips += 1;
            s.title = Some(format!("previous {}", s.skips));
            s.new_track();
        })
    }
    fn set_position(&self, track: ObjectPath<'_>, us: i64) -> zbus::fdo::Result<()> {
        let mut is_said = false;
        self.call(&format!("SetPosition {us}"), |s| {
            let is_within = us >= 0 && s.length.as_ref().and_then(|l| l.as_i64()).is_none_or(|l| us <= l);
            if is_within && track.as_str() == s.track_id() {
                s.position = us;
                s.since = Instant::now();
                is_said = !s.is_seek_unsaid;
            }
        })?;
        if is_said {
            let _ = self.1.send(Some(serde_json::json!({ "seeked": us }).to_string()));
        }
        Ok(())
    }
    #[zbus(property)]
    fn position(&self) -> zbus::fdo::Result<i64> {
        let s = self.0.lock().unwrap();
        // One that fails is left out of an answer of them all.
        if s.has_position { Ok(s.position_now()) } else { Err(zbus::fdo::Error::NotSupported("no position here".into())) }
    }
    #[zbus(property)]
    fn rate(&self) -> f64 {
        self.0.lock().unwrap().rate()
    }
    #[zbus(property)]
    async fn playback_status(&self) -> String {
        let (is_speaking, is_said) = {
            let s = self.0.lock().unwrap();
            (s.is_speaking_at_each_read, s.is_saying_reads)
        };
        if is_said {
            say("fake-player: read");
        }
        if is_speaking {
            // The loop's signal goes out while this waits.
            let _ = self.1.send(None);
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        let mut hold = self.2.clone();
        while *hold.borrow_and_update() {
            if hold.changed().await.is_err() {
                break;
            }
        }
        self.0.lock().unwrap().status.clone()
    }
    #[zbus(property)]
    fn metadata(&self) -> HashMap<String, OwnedValue> {
        let mut s = self.0.lock().unwrap();
        if s.is_new_at_each_read {
            s.new_track();
            s.title = Some(format!("read {}", s.track));
        }
        if let Some((_, before)) = s.at_read.as_mut().filter(|(_, before)| *before > 0) {
            *before -= 1;
        } else if let Some((change, _)) = s.at_read.take() {
            if change["isOnce"] == true {
                let mut other = s.clone();
                other.set_song(&change);
                return other.metadata();
            }
            s.set_song(&change);
            if let Some(ms) = change.get("announceAfter").and_then(|v| v.as_u64()) {
                let say_so = self.1.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
                    let _ = say_so.send(None);
                });
            }
        }
        s.metadata()
    }
    #[zbus(property)]
    fn can_control(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn can_play(&self) -> bool {
        self.0.lock().unwrap().can[0]
    }
    #[zbus(property)]
    fn can_pause(&self) -> bool {
        self.0.lock().unwrap().can[1]
    }
    #[zbus(property)]
    fn can_go_next(&self) -> bool {
        self.0.lock().unwrap().can[2]
    }
    #[zbus(property)]
    fn can_go_previous(&self) -> bool {
        self.0.lock().unwrap().can[3]
    }
    #[zbus(property)]
    fn can_seek(&self) -> bool {
        self.0.lock().unwrap().can[4]
    }
}

struct Root(Arc<Mutex<State>>);

#[interface(name = "org.mpris.MediaPlayer2")]
impl Root {
    #[zbus(property)]
    fn identity(&self) -> String {
        self.0.lock().unwrap().identity.clone()
    }
}

/// A player that answers every call with an error of these words.
fn only_errors(name: &str, words: &str) -> Result<(), Box<dyn std::error::Error>> {
    std::thread::spawn(|| {
        for line in std::io::stdin().lock().lines() {
            if line.is_err() || line.is_ok_and(|l| l.trim() == "quit") {
                break;
            }
        }
        std::process::exit(0);
    });
    tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(async move {
        let conn = zbus::connection::Builder::session()?.name(format!("{ROOT}.{name}"))?.build().await?;
        let mut messages = zbus::MessageStream::from(&conn);
        say("fake-player: ready");
        while let Some(message) = messages.next().await {
            let message = message?;
            if message.message_type() == MessageType::MethodCall {
                conn.reply_error(&message.header(), "org.example.Error.Words", &words).await?;
            }
        }
        Ok(())
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let name = std::env::args().nth(1).ok_or("usage: kit-system-fake-player NAME [--hold | --errors WORDS]")?;
    if std::env::args().nth(2).as_deref() == Some("--errors") {
        return only_errors(&name, &std::env::args().nth(3).unwrap_or_default());
    }
    let (hold_tx, hold_rx) = tokio::sync::watch::channel(std::env::args().nth(2).as_deref() == Some("--hold"));
    let state = Arc::new(Mutex::new(State {
        identity: name.clone(),
        status: "Stopped".into(),
        title: None,
        bytes: 0,
        artist: None,
        can: [true; 5],
        refusal: None,
        is_refused_as_gone: false,
        skips: 0,
        track: 0,
        length: None,
        art_url: None,
        at_read: None,
        has_position: true,
        is_track_unsaid: false,
        is_seek_unsaid: false,
        is_new_at_each_read: false,
        is_speaking_at_each_read: false,
        is_saying_reads: false,
        rate: serde_json::json!(1.0),
        position: 0,
        since: Instant::now(),
    }));

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Option<String>>();
    let called_tx = tx.clone();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if tx.send(Some(line)).is_err() {
                break;
            }
        }
        std::process::exit(0);
    });

    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(async move {
        let conn = zbus::connection::Builder::session()?
            .name(format!("{ROOT}.{name}"))?
            .serve_at(PATH, Root(state.clone()))?
            .serve_at(PATH, Player(state.clone(), called_tx, hold_rx))?
            .build()
            .await?;
        say("fake-player: ready");
        say(&format!("fake-player: is {} {}", conn.unique_name().expect("a unique name"), std::process::id()));
        let emit = |props: HashMap<&'static str, Value<'static>>, interface: &'static str| {
            let conn = conn.clone();
            async move {
                conn.emit_signal(None::<BusName>, PATH, "org.freedesktop.DBus.Properties", "PropertiesChanged", &(interface, props, Vec::<&str>::new()))
                    .await
            }
        };
        loop {
            let Some(line) = rx.recv().await else { break };
            // A call changed the state: say so, as a real player does.
            let Some(line) = line else {
                let props = state.lock().unwrap().player_props();
                emit(props, PLAYER).await?;
                continue;
            };
            if line.trim() == "quit" {
                std::process::exit(0);
            }
            let Ok(change) = serde_json::from_str::<serde_json::Value>(&line) else {
                eprintln!("fake-player: not JSON: {line}");
                continue;
            };
            let seek = |us: i64| {
                let conn = conn.clone();
                async move { conn.emit_signal(None::<BusName>, PATH, PLAYER, "Seeked", &(us,)).await }
            };
            // A call moved it.
            if let Some(us) = change.get("seeked").and_then(|n| n.as_i64()) {
                seek(us).await?;
                continue;
            }
            if let Some(us) = change.get("seek").and_then(|n| n.as_i64()) {
                {
                    let mut s = state.lock().unwrap();
                    s.position = us;
                    s.since = Instant::now();
                }
                seek(us).await?;
                say("fake-player: set");
                continue;
            }
            if let Some(n) = change.get("seeks").and_then(|n| n.as_u64()) {
                // A thousand a second on average: the ticks a late one missed come at once.
                let mut tick = tokio::time::interval(std::time::Duration::from_millis(1));
                for i in 0..n as i64 {
                    tick.tick().await;
                    let us = 1_000_000 + i * 1000;
                    {
                        let mut s = state.lock().unwrap();
                        s.position = us;
                        s.since = Instant::now();
                    }
                    seek(us).await?;
                }
                say("fake-player: seeked");
                continue;
            }
            if let Some(n) = change.get("flood").and_then(|n| n.as_u64()) {
                let is_paced = change["isPaced"] != false;
                for i in 0..n {
                    let props = {
                        let mut s = state.lock().unwrap();
                        s.title = Some(format!("flood {i}"));
                        s.player_props()
                    };
                    emit(props, PLAYER).await?;
                    if is_paced {
                        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
                    }
                }
                say("fake-player: flooded");
                continue;
            }
            if change["leave"] == true {
                let own = format!("{ROOT}.{name}");
                conn.release_name(own.clone()).await?;
                conn.request_name(own).await?;
                say("fake-player: set");
                continue;
            }
            let names = |key: &str| change[key].as_array().into_iter().flatten().filter_map(|v| v.as_str()).map(|n| format!("{ROOT}.{n}")).collect::<Vec<_>>();
            for its in names("release") {
                conn.release_name(its).await?;
            }
            for its in names("take") {
                conn.request_name(its).await?;
            }
            let (props, identity) = {
                let mut s = state.lock().unwrap();
                if let Some(v) = change.get("speakAtEachRead").and_then(|v| v.as_bool()) {
                    s.is_speaking_at_each_read = v;
                }
                if let Some(v) = change.get("sayReads").and_then(|v| v.as_bool()) {
                    s.is_saying_reads = v;
                }
                if let Some(v) = change.get("status").and_then(|v| v.as_str()) {
                    s.settle();
                    s.status = v.into();
                }
                if let Some(v) = change.get("rate") {
                    s.settle();
                    s.rate = v.clone();
                }
                s.set_song(&change);
                if let Some(v) = change.get("atRead") {
                    s.at_read = Some((v.clone(), v["afterReads"].as_u64().unwrap_or(0)));
                }
                if let Some(v) = change.get("signalTrack").and_then(|v| v.as_bool()) {
                    s.is_track_unsaid = !v;
                }
                if let Some(v) = change.get("saySeeks").and_then(|v| v.as_bool()) {
                    s.is_seek_unsaid = !v;
                }
                if let Some(v) = change.get("newAtEachRead").and_then(|v| v.as_bool()) {
                    s.is_new_at_each_read = v;
                }
                if let Some(v) = change.get("length") {
                    s.length = (!v.is_null()).then(|| v.clone());
                }
                if let Some(us) = change.get("position").and_then(|v| v.as_i64()) {
                    s.position = us;
                    s.since = Instant::now();
                }
                if let Some(v) = change.get("hasPosition").and_then(|v| v.as_bool()) {
                    s.has_position = v;
                }
                if let Some(n) = change.get("bytes").and_then(|v| v.as_u64()) {
                    s.bytes = n as usize;
                }
                if let Some(v) = change.get("artist") {
                    s.artist = v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect());
                }
                if let Some(v) = change.get("hold").and_then(|v| v.as_bool()) {
                    let _ = hold_tx.send(v);
                }
                for (key, is_gone) in [("refuse", false), ("gone", true)] {
                    if let Some(v) = change.get(key) {
                        s.refusal = v.as_str().map(str::to_string);
                        s.is_refused_as_gone = is_gone;
                    }
                }
                for (i, k) in ["canPlay", "canPause", "canGoNext", "canGoPrevious", "canSeek"].iter().enumerate() {
                    if let Some(v) = change.get(*k).and_then(|v| v.as_bool()) {
                        s.can[i] = v;
                    }
                }
                let identity = change.get("identity").and_then(|v| v.as_str()).map(|v| {
                    s.identity = v.into();
                    v.to_string()
                });
                (s.player_props(), identity)
            };
            if change["isSilent"] == true {
                say("fake-player: set");
                continue;
            }
            emit(props, PLAYER).await?;
            if let Some(identity) = identity {
                emit(HashMap::from([("Identity", Value::from(identity))]), ROOT).await?;
            }
            say("fake-player: set");
        }
        Ok::<(), Box<dyn std::error::Error>>(())
    })
}

/// A value of the JSON on its input, as sent on the bus: lies included.
fn as_value(v: &serde_json::Value) -> Option<Value<'static>> {
    match v {
        serde_json::Value::Number(n) => n.as_i64().map(Value::from).or_else(|| n.as_u64().map(Value::from)).or_else(|| n.as_f64().map(Value::from)),
        serde_json::Value::String(s) => Some(match s.as_str() {
            "NaN" => Value::from(f64::NAN),
            "Infinity" => Value::from(f64::INFINITY),
            "-Infinity" => Value::from(f64::NEG_INFINITY),
            _ => Value::from(s.clone()),
        }),
        serde_json::Value::Bool(b) => Some(Value::from(*b)),
        _ => None,
    }
}

fn say(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{text}");
    let _ = out.flush();
}
