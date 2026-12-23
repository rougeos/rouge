//! `kit-system-fake-player NAME`: a stand-in media player, for the checks only.
//!
//! On the bus at DBUS_SESSION_BUS_ADDRESS (a private bus the check starts), it takes the name
//! `org.mpris.MediaPlayer2.NAME` and answers what `kit-system player` reads and calls: the media
//! player interface's root (`Identity`) and player (`PlaybackStatus`, `Metadata`, the `Can`
//! properties; `Play`, `Pause`, `Next`, `Previous`), with the change signal a real player sends.
//! Each player is a process of its own, so that a check can stop one (a player that never
//! answers) with SIGSTOP.
//!
//! Its standard input takes one line of JSON a change:
//! `{"status":"Playing","title":"A","artist":["B"],"identity":"C","canGoNext":false}`;
//! `{"refuse":"words"}` makes its methods fail with those words, `{"refuse":null}` undoes it;
//! `{"flood":N}` changes its title N times, a millisecond apart. Started with `--hold` (or after
//! `{"hold":true}`), it answers no read of its player's properties until `{"hold":false}`: a player
//! that never answers, from its first moment. `quit`, or the end of the input,
//! ends it: the player goes from the bus. It prints `fake-player: ready` once it holds the name,
//! `fake-player: set` after each change, and `fake-player: called METHOD` for each call.
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::sync::{Arc, Mutex};

use zbus::interface;
use zbus::names::BusName;
use zbus::zvariant::{OwnedValue, Value};

const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const ROOT: &str = "org.mpris.MediaPlayer2";

#[derive(Clone, Debug)]
struct State {
    identity: String,
    status: String,
    title: Option<String>,
    artist: Option<Vec<String>>,
    can: [bool; 4],
    refusal: Option<String>,
    skips: u32,
}

const CAN: [&str; 4] = ["CanPlay", "CanPause", "CanGoNext", "CanGoPrevious"];

impl State {
    fn metadata(&self) -> HashMap<String, OwnedValue> {
        let mut m = HashMap::new();
        if let Some(t) = &self.title {
            m.insert("xesam:title".to_string(), OwnedValue::try_from(Value::from(t.clone())).unwrap());
        }
        if let Some(a) = &self.artist {
            m.insert("xesam:artist".to_string(), OwnedValue::try_from(Value::from(a.clone())).unwrap());
        }
        m
    }

    fn player_props(&self) -> HashMap<&'static str, Value<'static>> {
        let mut p = HashMap::from([
            ("PlaybackStatus", Value::from(self.status.clone())),
            ("Metadata", Value::from(self.metadata())),
            ("CanControl", Value::from(true)),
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
            return Err(zbus::fdo::Error::Failed(words.clone()));
        }
        change(&mut s);
        let _ = self.1.send(None);
        Ok(())
    }
}

#[interface(name = "org.mpris.MediaPlayer2.Player")]
impl Player {
    fn play(&self) -> zbus::fdo::Result<()> {
        self.call("Play", |s| s.status = "Playing".into())
    }
    fn pause(&self) -> zbus::fdo::Result<()> {
        self.call("Pause", |s| s.status = "Paused".into())
    }
    fn next(&self) -> zbus::fdo::Result<()> {
        self.call("Next", |s| {
            s.skips += 1;
            s.title = Some(format!("next {}", s.skips));
        })
    }
    fn previous(&self) -> zbus::fdo::Result<()> {
        self.call("Previous", |s| {
            s.skips += 1;
            s.title = Some(format!("previous {}", s.skips));
        })
    }
    #[zbus(property)]
    async fn playback_status(&self) -> String {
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
        self.0.lock().unwrap().metadata()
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
}

struct Root(Arc<Mutex<State>>);

#[interface(name = "org.mpris.MediaPlayer2")]
impl Root {
    #[zbus(property)]
    fn identity(&self) -> String {
        self.0.lock().unwrap().identity.clone()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let name = std::env::args().nth(1).ok_or("usage: kit-system-fake-player NAME [--hold]")?;
    let (hold_tx, hold_rx) = tokio::sync::watch::channel(std::env::args().nth(2).as_deref() == Some("--hold"));
    let state = Arc::new(Mutex::new(State {
        identity: name.clone(),
        status: "Stopped".into(),
        title: None,
        artist: None,
        can: [true; 4],
        refusal: None,
        skips: 0,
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
            if let Some(n) = change.get("flood").and_then(|n| n.as_u64()) {
                for i in 0..n {
                    let props = {
                        let mut s = state.lock().unwrap();
                        s.title = Some(format!("flood {i}"));
                        s.player_props()
                    };
                    emit(props, PLAYER).await?;
                    tokio::time::sleep(std::time::Duration::from_millis(1)).await;
                }
                say("fake-player: flooded");
                continue;
            }
            let (props, identity) = {
                let mut s = state.lock().unwrap();
                if let Some(v) = change.get("status").and_then(|v| v.as_str()) {
                    s.status = v.into();
                }
                if let Some(v) = change.get("title") {
                    s.title = v.as_str().map(str::to_string);
                }
                if let Some(v) = change.get("artist") {
                    s.artist = v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect());
                }
                if let Some(v) = change.get("hold").and_then(|v| v.as_bool()) {
                    let _ = hold_tx.send(v);
                }
                if let Some(v) = change.get("refuse") {
                    s.refusal = v.as_str().map(str::to_string);
                }
                for (i, k) in ["canPlay", "canPause", "canGoNext", "canGoPrevious"].iter().enumerate() {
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
            emit(props, PLAYER).await?;
            if let Some(identity) = identity {
                emit(HashMap::from([("Identity", Value::from(identity))]), ROOT).await?;
            }
            say("fake-player: set");
        }
        Ok::<(), Box<dyn std::error::Error>>(())
    })
}

fn say(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{text}");
    let _ = out.flush();
}
