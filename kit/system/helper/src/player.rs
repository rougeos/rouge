//! The player family: the source `player.current`, the media player the bar shows, read from the
//! players that announce themselves on the session bus by the media player interface (MPRIS).
//!
//! What the app is told, one line each time it changes:
//! - `noService`: no session bus;
//! - `unknown`: a player is there that the helper has not read (past the cap of players kept, or
//!   one that did not answer), and none of those it has read is playing;
//! - a value: `isPresent` (false with no player), then the player's `player` (a small number the
//!   helper counts, never a bus name), its `name`, `title`, `artist` and `state`, and what it says
//!   it can do (`canPlay`, `canPause`, `canGoNext`, `canGoPrevious`).
//!
//! Which player: the last to start playing. With none seen to start since the helper started, the
//! first playing one, then the first paused one, then the first, in the order of their names; so
//! two apps' helpers can show different players until one starts playing.
//!
//! A write `{"action":"play"|"pause"|"next"|"previous","player":N}` goes to the player shown, and
//! only if N is still its number: a write pressed on another player is answered superseded and
//! touches nobody. Nothing is polled: the helper sleeps on its channel until the bus, the app or a
//! call's end says something, or until the next line may be written.
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::time::Duration;

use futures_lite::StreamExt;
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio::time::Instant;
use zbus::message::Type as MessageType;
use zbus::zvariant::{OwnedValue, Value};
use zbus::{Connection, MatchRule, MessageStream};

use crate::lines;

const SOURCE: &str = "player.current";
const PREFIX: &str = "org.mpris.MediaPlayer2";
const PATH: &str = "/org/mpris/MediaPlayer2";
const ROOT_INTERFACE: &str = "org.mpris.MediaPlayer2";
const PLAYER_INTERFACE: &str = "org.mpris.MediaPlayer2.Player";

/// How long a player has to answer a read or a call.
const CALL_LIMIT: Duration = Duration::from_secs(2);
/// The most players kept; past it a newcomer is not read (a desktop has a few; any program on the
/// bus can announce many).
const MAX_PLAYERS: usize = 32;
/// The longest name, and the longest title or artist, in characters.
const MAX_NAME: usize = 128;
const MAX_TEXT: usize = 256;
/// The longest refusal passed on.
const MAX_DETAIL: usize = 400;
/// The least time between two lines to the app: ten a second at most, the last value winning.
const LINE_GAP: Duration = Duration::from_millis(100);
/// The most skips (next, previous) waiting; past it the oldest waiting one is superseded.
const MAX_SKIPS: usize = 8;

enum Event {
    Input(Vec<u8>),
    InputEnded,
    /// A name of the namespace changed owner: (name, old owner, new owner).
    Owner(String, String, String),
    /// A player's properties changed: (its unique name, the interface, the values, the names of
    /// those that changed without their value).
    Changed(String, String, HashMap<String, OwnedValue>, Vec<String>),
    /// A player was read: its unique name, and its root's and player's properties.
    Read(String, Option<(HashMap<String, OwnedValue>, HashMap<String, OwnedValue>)>),
    /// A write's call ended.
    Called(u64, Json),
    BusEnded,
}

/// Writes the source's state, and again at each change, until the input ends or the bus goes.
pub async fn run() {
    let (tx, mut rx) = unbounded_channel::<Event>();
    crate::input::spawn(
        {
            let tx = tx.clone();
            move |line| tx.send(Event::Input(line)).is_ok()
        },
        {
            let tx = tx.clone();
            move || {
                let _ = tx.send(Event::InputEnded);
            }
        },
    );

    let conn = match Connection::session().await {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("kit-system: player: no session bus: {e}");
            lines::send(&json!({ "source": SOURCE, "state": "noService" }));
            // Nothing to write to: each write is unavailable, until the input ends.
            while let Some(event) = rx.recv().await {
                match event {
                    Event::Input(line) => {
                        let id = serde_json::from_slice::<Json>(&line).ok().and_then(|o| o["id"].as_u64());
                        lines::send(&answer(id, json!({ "result": "unavailable" })));
                    }
                    Event::InputEnded => return,
                    _ => {}
                }
            }
            return;
        }
    };
    if let Err(e) = subscribe(&conn, &tx).await {
        eprintln!("kit-system: player: cannot subscribe: {e}");
        lines::send(&json!({ "source": SOURCE, "state": "unknown" }));
        while let Some(event) = rx.recv().await {
            if let Event::InputEnded = event {
                return;
            }
        }
        return;
    }

    let mut model = Model::default();
    // The players being read, and those of them that said something meanwhile: a read's answer and
    // a change can reach this loop in another order than the player sent them, so such a player is
    // read once more after, which no change can then be older than.
    let mut reading: HashSet<String> = HashSet::new();
    let mut stale: HashSet<String> = HashSet::new();
    // The players there at the start: the first line waits until each is read or its bound ends.
    let mut is_starting = true;
    for (name, owner) in players_now(&conn).await {
        if model.name_owned(&name, &owner) && reading.insert(owner.clone()) {
            spawn_read(&conn, &tx, owner);
        }
    }
    let mut out = Throttle::default();
    let mut writes = Writes::default();

    loop {
        if is_starting && reading.is_empty() {
            is_starting = false;
        }
        if !is_starting {
            out.offer(model.line(), Instant::now());
            // A change of player supersedes the writes pressed on the one before.
            if writes.shown != model.shown_id() {
                writes.shown = model.shown_id();
                writes.supersede_waiting();
            }
            writes.start_next(&conn, &tx, &model);
        }
        let event = match out.due {
            Some(at) => match tokio::time::timeout_at(at, rx.recv()).await {
                Ok(Some(e)) => e,
                Ok(None) => return,
                Err(_) => {
                    out.flush(Instant::now());
                    continue;
                }
            },
            None => match rx.recv().await {
                Some(e) => e,
                None => return,
            },
        };
        match event {
            Event::InputEnded | Event::BusEnded => return,
            Event::Owner(name, old, new) => {
                if !old.is_empty() {
                    model.name_lost(&name, &old);
                }
                if !new.is_empty() && model.name_owned(&name, &new) && reading.insert(new.clone()) {
                    spawn_read(&conn, &tx, new);
                }
            }
            Event::Changed(owner, interface, values, invalidated) => {
                let applied = model.apply(&owner, &interface, &values);
                // A player not read yet (it did not answer), or one that names what changed
                // without its value: read whole again; and once more after a read in flight.
                let needs_read = matches!(applied, Applied::ReadAgain) || (matches!(applied, Applied::Done) && !invalidated.is_empty());
                if reading.contains(&owner) {
                    if !matches!(applied, Applied::Ignored) {
                        stale.insert(owner);
                    }
                } else if needs_read {
                    reading.insert(owner.clone());
                    spawn_read(&conn, &tx, owner);
                }
            }
            Event::Read(owner, props) => {
                reading.remove(&owner);
                match props {
                    Some((root, player)) => model.read(&owner, &root, &player, !is_starting),
                    None => eprintln!("kit-system: player: a player did not answer in {} s; left out until it changes", CALL_LIMIT.as_secs()),
                }
                if stale.remove(&owner) && model.is_kept(&owner) {
                    reading.insert(owner.clone());
                    spawn_read(&conn, &tx, owner);
                }
            }
            Event::Called(id, result) => writes.called(id, result),
            Event::Input(line) => writes.take(&line, &model),
        }
    }
}

/// The names of the namespace now, with their owners.
async fn players_now(conn: &Connection) -> Vec<(String, String)> {
    let call = async {
        let names: Vec<String> = conn
            .call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "ListNames", &())
            .await?
            .body()
            .deserialize()?;
        let mut found = Vec::new();
        for name in names.into_iter().filter(|n| is_player_name(n)) {
            let owner: zbus::Result<String> = async {
                conn.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "GetNameOwner", &(&name,))
                    .await?
                    .body()
                    .deserialize()
            }
            .await;
            // Gone between the two calls: its owner's change is on its way.
            if let Ok(owner) = owner {
                found.push((name, owner));
            }
        }
        zbus::Result::Ok(found)
    };
    match tokio::time::timeout(CALL_LIMIT, call).await {
        Ok(Ok(found)) => found,
        Ok(Err(e)) => {
            eprintln!("kit-system: player: cannot list the players: {e}");
            Vec::new()
        }
        Err(_) => {
            eprintln!("kit-system: player: the bus did not list its names in {} s", CALL_LIMIT.as_secs());
            Vec::new()
        }
    }
}

fn is_player_name(name: &str) -> bool {
    name.strip_prefix(PREFIX).is_some_and(|rest| rest.starts_with('.') && rest.len() > 1)
}

/// The names of the namespace changing owner, and every player's change of properties, on the
/// loop's channel. Subscribed before the first read, so that a change between the two is not
/// lost. The bus filters both, so that the bus's other traffic never wakes the helper.
async fn subscribe(conn: &Connection, tx: &UnboundedSender<Event>) -> zbus::Result<()> {
    let owners = MatchRule::builder()
        .msg_type(MessageType::Signal)
        .sender("org.freedesktop.DBus")?
        .interface("org.freedesktop.DBus")?
        .member("NameOwnerChanged")?
        .arg0ns(PREFIX)?
        .build();
    let changes = MatchRule::builder()
        .msg_type(MessageType::Signal)
        .interface("org.freedesktop.DBus.Properties")?
        .member("PropertiesChanged")?
        .path(PATH)?
        .build();
    let owners = MessageStream::for_match_rule(owners, conn, Some(64)).await?;
    let changes = MessageStream::for_match_rule(changes, conn, Some(256)).await?;
    let tx = tx.clone();
    tokio::spawn(async move {
        let mut events = owners.or(changes);
        while let Some(m) = events.next().await {
            let Ok(m) = m else { continue };
            let header = m.header();
            let event = if header.member().is_some_and(|n| n.as_str() == "NameOwnerChanged") {
                m.body().deserialize::<(String, String, String)>().ok().map(|(n, o, w)| Event::Owner(n, o, w))
            } else {
                let sender = header.sender().map(|s| s.to_string());
                let body = m.body().deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>().ok();
                sender.zip(body).map(|(s, (i, v, inv))| Event::Changed(s, i, v, inv))
            };
            if let Some(event) = event
                && tx.send(event).is_err()
            {
                return;
            }
        }
        let _ = tx.send(Event::BusEnded);
    });
    Ok(())
}

/// Reads a player whole, in a task of its own with its bound, so that a player that never answers
/// holds up nobody.
fn spawn_read(conn: &Connection, tx: &UnboundedSender<Event>, owner: String) {
    let conn = conn.clone();
    let tx = tx.clone();
    tokio::spawn(async move {
        let get_all = |interface: &'static str| {
            let conn = conn.clone();
            let owner = owner.clone();
            async move {
                let reply = conn
                    .call_method(Some(owner.as_str()), PATH, Some("org.freedesktop.DBus.Properties"), "GetAll", &(interface,))
                    .await?;
                reply.body().deserialize::<HashMap<String, OwnedValue>>()
            }
        };
        let read = tokio::time::timeout(CALL_LIMIT, async {
            let player = get_all(PLAYER_INTERFACE).await?;
            // A player whose root says nothing is still a player: its name is then unknown.
            let root = get_all(ROOT_INTERFACE).await.unwrap_or_default();
            zbus::Result::Ok((root, player))
        })
        .await;
        let props = match read {
            Ok(Ok(props)) => Some(props),
            Ok(Err(e)) => {
                eprintln!("kit-system: player: cannot read a player: {e}");
                None
            }
            Err(_) => None,
        };
        let _ = tx.send(Event::Read(owner, props));
    });
}

/// The lines to the app, at most one each LINE_GAP: a value that comes sooner waits for the gap's
/// end, and a later one replaces it. So no change waits longer than the gap.
#[derive(Default)]
struct Throttle {
    last: String,
    sent_at: Option<Instant>,
    waiting: Option<Json>,
    due: Option<Instant>,
}

impl Throttle {
    fn offer(&mut self, line: Json, now: Instant) {
        if line.to_string() == self.last {
            self.waiting = None;
            self.due = None;
            return;
        }
        match self.sent_at.map(|at| at + LINE_GAP).filter(|due| *due > now) {
            Some(due) => {
                self.waiting = Some(line);
                self.due = Some(due);
            }
            None => self.send(line, now),
        }
    }

    fn flush(&mut self, now: Instant) {
        self.due = None;
        if let Some(line) = self.waiting.take() {
            self.send(line, now);
        }
    }

    fn send(&mut self, line: Json, now: Instant) {
        lines::send(&line);
        self.last = line.to_string();
        self.sent_at = Some(now);
        self.waiting = None;
        self.due = None;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Play,
    Pause,
    Next,
    Previous,
}

impl Action {
    fn method(self) -> &'static str {
        match self {
            Action::Play => "Play",
            Action::Pause => "Pause",
            Action::Next => "Next",
            Action::Previous => "Previous",
        }
    }

    fn is_skip(self) -> bool {
        matches!(self, Action::Next | Action::Previous)
    }
}

/// The writes: one call at a time, the others waiting in order.
#[derive(Default)]
struct Writes {
    /// The player shown when the waiting writes were pressed.
    shown: Option<u64>,
    running: Option<u64>,
    waiting: VecDeque<(u64, Action, u64)>,
}

impl Writes {
    /// A write from the app: checked, then waiting. A waiting play or pause is replaced by a later
    /// play or pause; skips count, up to MAX_SKIPS waiting.
    fn take(&mut self, line: &[u8], model: &Model) {
        let (id, action, player) = match parse_write(line) {
            Ok(w) => w,
            Err((id, result)) => return lines::send(&answer(id, result)),
        };
        let Some(shown) = model.shown_id() else {
            return lines::send(&answer(Some(id), json!({ "result": "unavailable" })));
        };
        if player != shown {
            return lines::send(&answer(Some(id), json!({ "result": "superseded" })));
        }
        if !action.is_skip() {
            if let Some(i) = self.waiting.iter().position(|w| !w.1.is_skip()) {
                let (old, _, _) = self.waiting.remove(i).expect("a waiting write");
                lines::send(&answer(Some(old), json!({ "result": "superseded" })));
            }
        } else if self.waiting.iter().filter(|w| w.1.is_skip()).count() >= MAX_SKIPS
            && let Some(i) = self.waiting.iter().position(|w| w.1.is_skip())
        {
            let (old, _, _) = self.waiting.remove(i).expect("a waiting write");
            lines::send(&answer(Some(old), json!({ "result": "superseded" })));
        }
        self.waiting.push_back((id, action, player));
    }

    fn supersede_waiting(&mut self) {
        for (id, _, _) in self.waiting.drain(..) {
            lines::send(&answer(Some(id), json!({ "result": "superseded" })));
        }
    }

    /// Starts the next waiting write, if none is running. One the player says it cannot do is
    /// refused at once: the interface says such a call does nothing, so "done" would be untrue.
    fn start_next(&mut self, conn: &Connection, tx: &UnboundedSender<Event>, model: &Model) {
        while self.running.is_none() {
            let Some((id, action, player)) = self.waiting.pop_front() else { return };
            let Some((owner, p)) = model.shown().filter(|(_, p)| p.id == player) else {
                lines::send(&answer(Some(id), json!({ "result": "superseded" })));
                continue;
            };
            let (can, what) = match action {
                Action::Play => (p.can[0], "play"),
                Action::Pause => (p.can[1], "pause"),
                Action::Next => (p.can[2], "go to the next item"),
                Action::Previous => (p.can[3], "go to the previous item"),
            };
            if !can {
                lines::send(&answer(Some(id), json!({ "result": "refused", "detail": format!("the player cannot {what} now") })));
                continue;
            }
            self.running = Some(id);
            let conn = conn.clone();
            let tx = tx.clone();
            let owner = owner.to_string();
            tokio::spawn(async move {
                let call = conn.call_method(Some(owner.as_str()), PATH, Some(PLAYER_INTERFACE), action.method(), &());
                let result = match tokio::time::timeout(CALL_LIMIT, call).await {
                    Ok(Ok(_)) => json!({ "result": "done" }),
                    Ok(Err(zbus::Error::MethodError(name, words, _))) if !is_gone(name.as_str()) => {
                        let words = words.as_deref().and_then(|w| clean(w, MAX_DETAIL)).unwrap_or_else(|| name.to_string());
                        json!({ "result": "refused", "detail": words })
                    }
                    Ok(Err(e)) => {
                        eprintln!("kit-system: player: a call to the player failed: {e}");
                        json!({ "result": "unavailable" })
                    }
                    Err(_) => {
                        let detail = format!("the player did not answer in {} s", CALL_LIMIT.as_secs());
                        eprintln!("kit-system: player: {detail}");
                        json!({ "result": "unavailable", "detail": detail })
                    }
                };
                let _ = tx.send(Event::Called(id, result));
            });
        }
    }

    fn called(&mut self, id: u64, result: Json) {
        if self.running == Some(id) {
            self.running = None;
            lines::send(&answer(Some(id), result));
        }
    }
}

/// The bus's errors for a player that has gone: not a refusal of the player's own.
fn is_gone(name: &str) -> bool {
    matches!(name, "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner" | "org.freedesktop.DBus.Error.NoReply")
}

fn answer(id: Option<u64>, mut result: Json) -> Json {
    result["source"] = json!(SOURCE);
    result["write"] = id.map_or(Json::Null, |id| json!(id));
    result
}

/// A write line: its id, its action and the player it was pressed on; or the answer to send.
fn parse_write(line: &[u8]) -> Result<(u64, Action, u64), (Option<u64>, Json)> {
    let o: Json = serde_json::from_slice(line).map_err(|_| (None, json!({ "result": "invalid", "detail": "not a line of JSON" })))?;
    let id = o["id"].as_u64();
    let invalid = |detail: &str| (id, json!({ "result": "invalid", "detail": detail }));
    let id = id.ok_or_else(|| invalid("a write needs a numeric id"))?;
    if o["write"] != json!(SOURCE) {
        return Err(invalid("no such source in this family"));
    }
    let action = match o["value"]["action"].as_str() {
        Some("play") => Action::Play,
        Some("pause") => Action::Pause,
        Some("next") => Action::Next,
        Some("previous") => Action::Previous,
        _ => return Err(invalid("the action is play, pause, next or previous")),
    };
    let player = o["value"]["player"].as_u64().ok_or_else(|| invalid("a write names the player it was pressed on"))?;
    Ok((id, action, player))
}

/// Text from a player, to be drawn by another app: control characters (C0, C1, the line and
/// paragraph separators) become a space, the bidirectional controls go, the ends are trimmed and
/// the rest is cut to `max` characters. Nothing left is `None`.
pub fn clean(text: &str, max: usize) -> Option<String> {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}' | '\u{2028}' | '\u{2029}' => out.push(' '),
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => {}
            c => out.push(c),
        }
    }
    let cut: String = out.trim().chars().take(max).collect();
    let cut = cut.trim_end().to_string();
    (!cut.is_empty()).then_some(cut)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Status {
    Playing,
    Paused,
    Stopped,
    #[default]
    Unknown,
}

/// What the source reads of a player, and nothing else.
#[derive(Debug, Default)]
struct Player {
    /// The number the app is given for it.
    id: u64,
    /// Its names in the namespace (one, nearly always).
    names: BTreeSet<String>,
    is_read: bool,
    name: Option<String>,
    title: Option<String>,
    artist: Option<String>,
    status: Status,
    /// Play, pause, next, previous.
    can: [bool; 4],
    /// When it was last seen to start playing (a count, larger is later).
    started: Option<u64>,
}

enum Applied {
    Done,
    Ignored,
    ReadAgain,
}

#[derive(Default)]
pub struct Model {
    /// The players kept, by their unique name on the bus.
    players: HashMap<String, Player>,
    /// Players past the cap, not kept: their unique names, with how many names each holds.
    not_kept: HashMap<String, usize>,
    next_id: u64,
    next_start: u64,
}

impl Model {
    /// A name of the namespace now owned by `owner`. True when the owner is a player new to the
    /// model, to be read.
    fn name_owned(&mut self, name: &str, owner: &str) -> bool {
        if !is_player_name(name) {
            return false;
        }
        if let Some(p) = self.players.get_mut(owner) {
            p.names.insert(name.to_string());
            return false;
        }
        if let Some(n) = self.not_kept.get_mut(owner) {
            *n += 1;
            return false;
        }
        if self.players.len() >= MAX_PLAYERS {
            if self.not_kept.is_empty() {
                eprintln!("kit-system: player: more than {MAX_PLAYERS} players; those past it are not read");
            }
            self.not_kept.insert(owner.to_string(), 1);
            return false;
        }
        self.next_id += 1;
        self.players.insert(owner.to_string(), Player { id: self.next_id, names: BTreeSet::from([name.to_string()]), ..Player::default() });
        true
    }

    fn name_lost(&mut self, name: &str, owner: &str) {
        if let Some(p) = self.players.get_mut(owner) {
            p.names.remove(name);
            if p.names.is_empty() {
                self.players.remove(owner);
            }
        } else if let Some(n) = self.not_kept.get_mut(owner) {
            *n -= 1;
            if *n == 0 {
                self.not_kept.remove(owner);
            }
        }
    }

    /// A player read whole. `is_news`: read after the start, so that a player found playing has
    /// just started.
    fn read(&mut self, owner: &str, root: &HashMap<String, OwnedValue>, player: &HashMap<String, OwnedValue>, is_news: bool) {
        let Some(p) = self.players.get_mut(owner) else { return };
        p.is_read = true;
        p.name = text(root, "Identity", MAX_NAME);
        Self::set_player(p, player, &mut self.next_start, is_news);
    }

    fn apply(&mut self, owner: &str, interface: &str, values: &HashMap<String, OwnedValue>) -> Applied {
        let Some(p) = self.players.get_mut(owner) else { return Applied::Ignored };
        if !p.is_read {
            return Applied::ReadAgain;
        }
        match interface {
            ROOT_INTERFACE => {
                if values.contains_key("Identity") {
                    p.name = text(values, "Identity", MAX_NAME);
                }
            }
            PLAYER_INTERFACE => Self::set_player(p, values, &mut self.next_start, true),
            _ => return Applied::Ignored,
        }
        Applied::Done
    }

    /// What a player's own interface says, all of it or the part that changed.
    fn set_player(p: &mut Player, values: &HashMap<String, OwnedValue>, next_start: &mut u64, may_start: bool) {
        if let Some(v) = values.get("PlaybackStatus") {
            let status = match string(v).as_deref() {
                Some("Playing") => Status::Playing,
                Some("Paused") => Status::Paused,
                Some("Stopped") => Status::Stopped,
                _ => Status::Unknown,
            };
            if status == Status::Playing && p.status != Status::Playing && may_start {
                *next_start += 1;
                p.started = Some(*next_start);
            }
            p.status = status;
        }
        if let Some(v) = values.get("Metadata") {
            let metadata = dict(v);
            p.title = metadata.as_ref().and_then(|m| text(m, "xesam:title", MAX_TEXT));
            p.artist = metadata.as_ref().and_then(|m| m.get("xesam:artist")).and_then(|a| {
                let names: Vec<String> = match strings(a) {
                    Some(list) => list.iter().filter_map(|s| clean(s, MAX_TEXT)).collect(),
                    None => string(a).and_then(|s| clean(&s, MAX_TEXT)).into_iter().collect(),
                };
                clean(&names.join(", "), MAX_TEXT)
            });
        }
        let can_control = values.get("CanControl").and_then(boolean);
        for (i, key) in ["CanPlay", "CanPause", "CanGoNext", "CanGoPrevious"].iter().enumerate() {
            if let Some(v) = values.get(*key) {
                p.can[i] = boolean(v) == Some(true);
            }
        }
        if can_control == Some(false) {
            p.can = [false; 4];
        }
    }

    /// The player shown, with its unique name.
    fn shown(&self) -> Option<(&str, &Player)> {
        let read = || self.players.iter().filter(|(_, p)| p.is_read);
        if let Some((o, p)) = read().filter(|(_, p)| p.started.is_some()).max_by_key(|(_, p)| p.started) {
            return Some((o.as_str(), p));
        }
        let first_name = |p: &Player| p.names.iter().next().cloned().unwrap_or_default();
        for status in [Status::Playing, Status::Paused] {
            if let Some((o, p)) = read().filter(|(_, p)| p.status == status).min_by_key(|(_, p)| first_name(p)) {
                return Some((o.as_str(), p));
            }
        }
        read().min_by_key(|(_, p)| first_name(p)).map(|(o, p)| (o.as_str(), p))
    }

    fn is_kept(&self, owner: &str) -> bool {
        self.players.contains_key(owner)
    }

    fn shown_id(&self) -> Option<u64> {
        self.shown().map(|(_, p)| p.id)
    }

    /// Players there that the source has not read: past the cap, or not answering.
    fn is_incomplete(&self) -> bool {
        !self.not_kept.is_empty() || self.players.values().any(|p| !p.is_read)
    }

    pub fn line(&self) -> Json {
        let shown = self.shown().map(|(_, p)| p);
        if self.is_incomplete() && shown.is_none_or(|p| p.status != Status::Playing) {
            return json!({ "source": SOURCE, "state": "unknown" });
        }
        let value = match shown {
            None => json!({
                "isPresent": false, "player": null, "name": null, "title": null, "artist": null, "state": null,
                "canPlay": false, "canPause": false, "canGoNext": false, "canGoPrevious": false,
            }),
            Some(p) => json!({
                "isPresent": true,
                "player": p.id,
                "name": p.name,
                "title": p.title,
                "artist": p.artist,
                "state": match p.status {
                    Status::Playing => json!("playing"),
                    Status::Paused => json!("paused"),
                    Status::Stopped => json!("stopped"),
                    Status::Unknown => Json::Null,
                },
                "canPlay": p.can[0], "canPause": p.can[1], "canGoNext": p.can[2], "canGoPrevious": p.can[3],
            }),
        };
        json!({ "source": SOURCE, "state": "value", "value": value })
    }
}

fn string(v: &OwnedValue) -> Option<String> {
    match &**v {
        Value::Str(s) => Some(s.as_str().to_string()),
        _ => None,
    }
}

fn boolean(v: &OwnedValue) -> Option<bool> {
    match &**v {
        Value::Bool(b) => Some(*b),
        _ => None,
    }
}

fn strings(v: &OwnedValue) -> Option<Vec<String>> {
    match &**v {
        Value::Array(a) => Some(
            a.iter()
                .filter_map(|x| match x {
                    Value::Str(s) => Some(s.as_str().to_string()),
                    _ => None,
                })
                .collect(),
        ),
        _ => None,
    }
}

fn dict(v: &OwnedValue) -> Option<HashMap<String, OwnedValue>> {
    v.try_clone().ok().and_then(|v| HashMap::<String, OwnedValue>::try_from(v).ok())
}

fn text(props: &HashMap<String, OwnedValue>, key: &str, max: usize) -> Option<String> {
    props.get(key).and_then(string).and_then(|s| clean(&s, max))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owned(v: Value<'static>) -> OwnedValue {
        OwnedValue::try_from(v).unwrap()
    }

    fn player(status: &str, title: &str) -> HashMap<String, OwnedValue> {
        let metadata: HashMap<String, OwnedValue> = HashMap::from([
            ("xesam:title".to_string(), owned(Value::from(title.to_string()))),
            ("xesam:artist".to_string(), owned(Value::from(vec!["One".to_string(), "Two".to_string()]))),
        ]);
        HashMap::from([
            ("PlaybackStatus".to_string(), owned(Value::from(status.to_string()))),
            ("Metadata".to_string(), owned(Value::from(metadata))),
            ("CanPlay".to_string(), owned(Value::from(true))),
            ("CanPause".to_string(), owned(Value::from(true))),
            ("CanGoNext".to_string(), owned(Value::from(false))),
            ("CanGoPrevious".to_string(), owned(Value::from(true))),
            ("CanControl".to_string(), owned(Value::from(true))),
        ])
    }

    fn root(name: &str) -> HashMap<String, OwnedValue> {
        HashMap::from([("Identity".to_string(), owned(Value::from(name.to_string())))])
    }

    fn add(m: &mut Model, n: &str, status: &str, is_news: bool) {
        assert!(m.name_owned(&format!("{PREFIX}.{n}"), &format!(":1.{n}")));
        m.read(&format!(":1.{n}"), &root(n), &player(status, &format!("{n} song")), is_news);
    }

    #[test]
    fn no_player_is_a_value() {
        let m = Model::default();
        assert_eq!(m.line()["value"]["isPresent"], json!(false));
    }

    #[test]
    fn one_player_whole() {
        let mut m = Model::default();
        add(&mut m, "a", "Paused", false);
        assert_eq!(
            m.line()["value"],
            json!({ "isPresent": true, "player": 1, "name": "a", "title": "a song", "artist": "One, Two", "state": "paused",
                    "canPlay": true, "canPause": true, "canGoNext": false, "canGoPrevious": true })
        );
    }

    #[test]
    fn the_last_to_start_playing_is_shown_and_the_next_when_it_goes() {
        let mut m = Model::default();
        add(&mut m, "b", "Playing", false);
        add(&mut m, "a", "Paused", false);
        // None seen to start: the first playing one.
        assert_eq!(m.line()["value"]["name"], json!("b"));
        let play = HashMap::from([("PlaybackStatus".to_string(), owned(Value::from("Playing".to_string())))]);
        m.apply(":1.a", PLAYER_INTERFACE, &play);
        assert_eq!(m.line()["value"]["name"], json!("a"));
        // Paused, it is still the last to have started.
        let pause = HashMap::from([("PlaybackStatus".to_string(), owned(Value::from("Paused".to_string())))]);
        m.apply(":1.a", PLAYER_INTERFACE, &pause);
        assert_eq!(m.line()["value"]["name"], json!("a"));
        m.name_lost(&format!("{PREFIX}.a"), ":1.a");
        assert_eq!(m.line()["value"]["name"], json!("b"));
        // A player that comes playing has just started.
        add(&mut m, "c", "Playing", true);
        assert_eq!(m.line()["value"]["name"], json!("c"));
    }

    #[test]
    fn a_player_not_read_makes_unknown_unless_one_plays() {
        let mut m = Model::default();
        add(&mut m, "a", "Paused", false);
        assert!(m.name_owned(&format!("{PREFIX}.slow"), ":1.slow"));
        assert_eq!(m.line(), json!({ "source": SOURCE, "state": "unknown" }));
        let play = HashMap::from([("PlaybackStatus".to_string(), owned(Value::from("Playing".to_string())))]);
        m.apply(":1.a", PLAYER_INTERFACE, &play);
        assert_eq!(m.line()["value"]["name"], json!("a"));
        assert!(matches!(m.apply(":1.slow", PLAYER_INTERFACE, &play), Applied::ReadAgain));
    }

    #[test]
    fn past_the_cap() {
        let mut m = Model::default();
        for i in 0..MAX_PLAYERS {
            add(&mut m, &format!("p{i:02}"), "Stopped", false);
        }
        assert!(!m.name_owned(&format!("{PREFIX}.extra"), ":1.extra"));
        assert_eq!(m.line()["state"], json!("unknown"));
        m.name_lost(&format!("{PREFIX}.extra"), ":1.extra");
        assert_eq!(m.line()["state"], json!("value"));
    }

    #[test]
    fn text_is_cleaned_and_cut() {
        assert_eq!(clean("a\u{0}b\nc\u{85}d\u{2028}e", 100).as_deref(), Some("a b c d e"));
        assert_eq!(clean("\u{202e}evil\u{2066}x\u{2069}\u{200f}", 100).as_deref(), Some("evilx"));
        assert_eq!(clean(" \t\u{202e}\n ", 100), None);
        assert_eq!(clean(&"é".repeat(10_000), MAX_TEXT).map(|s| s.chars().count()), Some(MAX_TEXT));
    }

    #[test]
    fn writes_are_read_whole() {
        assert_eq!(parse_write(br#"{"write":"player.current","id":3,"value":{"action":"next","player":2}}"#).unwrap(), (3, Action::Next, 2));
        assert!(matches!(parse_write(br#"{"write":"player.current","id":3,"value":{"action":"next"}}"#), Err((Some(3), _))));
        assert!(matches!(parse_write(br#"{"write":"player.current","id":3,"value":{"action":"stop","player":1}}"#), Err((Some(3), _))));
        assert!(matches!(parse_write(b"nope"), Err((None, _))));
    }
}
