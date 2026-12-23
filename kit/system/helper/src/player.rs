//! The player family: the source `player.current`, the media player the bar shows, read from the
//! players that announce themselves on the session bus by the media player interface (MPRIS).
//!
//! What the app is told, one line each time it changes:
//! - `noService`: no session bus that answers;
//! - `unknown`: a player is there that the helper has not read (past the cap of players kept, or
//!   one that did not answer), and none of those it has read is playing; or the bus lets nobody
//!   follow it;
//! - a value: `isPresent` (false with no player), then the player's `player` (a small number the
//!   helper counts, never a bus name), its `appId`, `title`, `artist` and `state`, and what it says
//!   it can do (`canPlay`, `canPause`, `canGoNext`, `canGoPrevious`, `canSeek`); the track's
//!   `length` in seconds, and its `position`, `{seconds, rate}`: where the track is as the line is written,
//!   and how fast it moves from there (0 when it does not), so that the app advances it itself.
//!
//! The app is the one behind the player, found from its process (kit_artwork::process), and null
//! where that is not certain: a program that is neither a sandboxed app nor one of the image's in
//! its own unit. The names a player gives itself, on the bus and in its `Identity`, are no app's
//! (D408): any program can take them, and neither is passed on.
//!
//! The position is read, never polled: a player does not signal it as it moves. It is read with
//! the player whole, again at a change of track, of state or of rate, and a seek (`Seeked`) says it
//! with no read. One read at a time a player: a change during one has it read once more after
//! (spaced, for a player that says something during each: reads.rs), and a seek during one has its
//! answer dropped, the seek being as new. A length or position that
//! is negative, not a number, past a week, or a position more than 5 s past the length, is not
//! believed: null. A rate outside 0.1 to 10 is taken as 1.
//!
//! Which player: the last to start playing. With none seen to start since the helper started, the
//! first playing one, then the first paused one, then the first, in the order of their names; so
//! two apps' helpers can show different players until one starts playing.
//!
//! A second source, `player.artwork`, is the picture of the song shown (artwork.rs), asked for only
//! while the app says that it watches it: `{"watch":["player.artwork"]}` on the input, and
//! `{"watch":[]}` once it does not. Both sources give the song's `track`, a number the helper
//! counts, so that a picture is never shown with another song.
//!
//! A write `{"action":"play"|"pause"|"next"|"previous","player":N}` goes to the player shown, and
//! only if N is still its number: a write pressed on another player is answered superseded and
//! touches nobody. `{"action":"seek","player":N,"track":M,"seconds":S}` goes to a place in its track,
//! and only in the song M; the player is given its own id of the track with it, so that one that has
//! just gone on to another passes it over. Nothing is polled: the helper sleeps on its channel until the bus, the app or a
//! call's end says something, or until the next line may be written. Only while there is no bus, or
//! none that answers, does it try again by the clock (bus.rs).
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::ops::RangeInclusive;
use std::sync::Arc;
use std::time::Duration;

use futures_lite::StreamExt;
use kit_artwork::process::Process;
use kit_artwork::song::{Digest, song};
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio::time::Instant;
use zbus::message::Type as MessageType;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MatchRule, MessageStream};

use crate::Outside;
use crate::artwork::{self, Address, Asker, Song, Step};
use crate::bus::{self, Failure, Tries};
use crate::lines;
use crate::reads::{Reads, Who};

const SOURCE: &str = "player.current";
const PREFIX: &str = "org.mpris.MediaPlayer2";
const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER_INTERFACE: &str = "org.mpris.MediaPlayer2.Player";

/// How long a player has to answer a read or a call.
const CALL_LIMIT: Duration = Duration::from_secs(2);
/// The most players kept; past it a newcomer is not read (a desktop has a few; any program on the
/// bus can announce many).
const MAX_PLAYERS: usize = 32;
/// The longest title or artist, in characters.
const MAX_TEXT: usize = 256;
/// The longest track's id kept, in bytes, and the one that means no track.
const MAX_TRACK_ID: usize = 4096;
const NO_TRACK: &str = "/org/mpris/MediaPlayer2/TrackList/NoTrack";
/// The longest refusal passed on.
const MAX_DETAIL: usize = 400;
/// The least time between two lines to the app: ten a second at most, the last value winning.
const LINE_GAP: Duration = Duration::from_millis(100);
/// The most skips (next, previous) waiting; past it the oldest waiting one is superseded.
const MAX_SKIPS: usize = 8;
/// The longest length, and the furthest position, believed: a week, in microseconds.
const MAX_SPAN_US: i64 = 7 * 24 * 3600 * 1_000_000;
/// How far past the track's length a position may be and still be believed (then as the length):
/// a player's clock and its length may not agree to the last moment.
const PAST_LENGTH_US: i64 = 5_000_000;
/// The rates believed; any other is taken as 1.
const RATES: RangeInclusive<f64> = 0.1..=10.0;

enum Event {
    Input(Vec<u8>),
    /// A name of the namespace changed owner: (name, old owner, new owner).
    Owner(String, String, String),
    /// A player's properties changed: (its unique name, the interface, the values, the names of
    /// those that changed without their value).
    Changed(String, String, HashMap<String, OwnedValue>, Vec<String>),
    /// A player was read: the app behind it, and its properties with when they were answered.
    Read(Who, Option<(Option<String>, HashMap<String, OwnedValue>, Instant)>),
    /// A player's position was read: the count of its position's changes when the read was sent,
    /// and the value with when it came.
    Position(Who, u64, Option<(OwnedValue, Instant)>),
    /// A player said it seeked: its unique name, the position, and when it was heard.
    Seeked(String, i64, Instant),
    /// A write's call ended.
    Called(u64, Json),
    /// The run for a picture ended.
    Artwork(artwork::Answer),
    BusEnded,
}

/// Writes the source's state, and again at each change, until the bus goes. The input's end ends
/// the process from the input's own thread, whatever this one waits for.
pub async fn run(outside: Outside) {
    let outside = Arc::new(outside);
    let (tx, mut rx) = unbounded_channel::<Event>();
    crate::input::spawn(
        {
            let tx = tx.clone();
            move |line| tx.send(Event::Input(line)).is_ok()
        },
        || std::process::exit(0),
    );

    let mut tries = Tries::new("player");
    let mut before = BeforeBus::default();
    let (conn, players) = loop {
        let failure = match before.during(connect(&tx), &mut rx).await {
            // Not beside `during`, which would pass over what the players say meanwhile.
            Ok((conn, listener)) => match bus::step("list the players", players_now(&conn)).await {
                Ok(players) => break (conn, players),
                Err(failure) => {
                    listener.abort();
                    failure
                }
            },
            Err(failure) => failure,
        };
        before.failed(failure.state);
        before.during(tokio::time::sleep(tries.failed(failure)), &mut rx).await;
    };

    let mut model = Model::default();
    let mut reads = Reads::default();
    // The players whose position alone is being read, and those of them to be asked once more after.
    let mut reading_position: HashSet<Who> = HashSet::new();
    let mut stale_position: HashSet<Who> = HashSet::new();
    // The players there at the start: the first line waits until each has answered once, or its
    // bound has ended. What one says meanwhile, which has it read again, holds up nobody.
    let mut starting: HashSet<Who> = HashSet::new();
    for (name, owner) in players {
        if model.name_owned(&name, &owner)
            && let Some(who) = model.who(&owner)
            && reads.want(&who, Instant::now())
        {
            starting.insert(who.clone());
            spawn_read(&conn, &tx, &outside, who);
        }
    }
    let mut out = Throttle::default();
    let mut writes = Writes::default();
    // The artwork: whether the app watches it, its rules, the way to end the run there is, and the
    // last line's song and picture.
    let mut is_artwork_watched = before.is_artwork_watched;
    let mut asker = Asker::default();
    let mut cancel: Option<oneshot::Sender<()>> = None;
    let mut last_artwork = None;

    loop {
        let is_starting = !starting.is_empty();
        // The line held for a new track's position, until when.
        let mut held = None;
        if !is_starting {
            let now = Instant::now();
            match model.line(now) {
                Ok(line) => out.offer(line, now),
                Err(until) => held = Some(until),
            }
            // A change of player supersedes the writes pressed on the one before.
            if writes.shown != model.shown_id() {
                writes.shown = model.shown_id();
                writes.supersede_waiting();
            }
            writes.start_next(&conn, &tx, &model);
        }
        let now = Instant::now();
        let song = model.song();
        asker.want(song.clone().filter(|_| is_artwork_watched && !is_starting), now);
        let ask_at = loop {
            match asker.next(now) {
                Step::Start(key) => {
                    let (end, ended) = oneshot::channel();
                    cancel = Some(end);
                    let tx = tx.clone();
                    tokio::spawn(async move {
                        let _ = tx.send(Event::Artwork(artwork::run(key, ended).await));
                    });
                }
                Step::Cancel => drop(cancel.take()),
                Step::Read(owner) => {
                    if let Some(who) = model.who(&owner)
                        && reads.want_for_artwork(&who, now)
                    {
                        spawn_read(&conn, &tx, &outside, who);
                    }
                }
                Step::Wait(until) => break until,
            }
        };
        // Its line comes after the song's own, never before.
        if is_artwork_watched && !is_starting && held.is_none() && out.due.is_none() && last_artwork != Some(asker.shown()) {
            last_artwork = Some(asker.shown());
            lines::send(&asker.line());
        }
        let event = match out.due.into_iter().chain(held).chain(ask_at).chain(reads.next_due()).min() {
            Some(at) => match tokio::time::timeout_at(at, rx.recv()).await {
                Ok(Some(e)) => e,
                Ok(None) => return,
                Err(_) => {
                    let now = Instant::now();
                    if out.due.is_some_and(|due| due <= now) {
                        out.flush(now);
                    }
                    for who in reads.due(now) {
                        spawn_read(&conn, &tx, &outside, who);
                    }
                    continue;
                }
            },
            None => match rx.recv().await {
                Some(e) => e,
                None => return,
            },
        };
        // Whether this is the answer of the read for the artwork, and if so whether there is one.
        let mut was_read = None;
        // The player whose position alone is to be read, if any.
        let mut position_wanted = None;
        match event {
            Event::BusEnded => return,
            Event::Owner(name, old, new) => {
                if let Some(who) = model.who(&old) {
                    model.name_lost(&name, &old);
                    if !model.is_kept(&who) {
                        reads.forget(&who);
                        starting.remove(&who);
                    }
                } else if !old.is_empty() {
                    model.name_lost(&name, &old);
                }
                if !new.is_empty()
                    && model.name_owned(&name, &new)
                    && let Some(who) = model.who(&new)
                    && reads.want(&who, Instant::now())
                {
                    spawn_read(&conn, &tx, &outside, who);
                }
            }
            Event::Changed(owner, interface, values, invalidated) => {
                let now = Instant::now();
                let applied = model.apply(&owner, &interface, &values, now);
                if let Some(who) = model.who(&owner).filter(|_| !matches!(applied, Applied::Ignored)) {
                    // A player not read yet (it did not answer), or one that names what changed
                    // without its value: read whole again; and once more after a read in flight.
                    if matches!(applied, Applied::ReadAgain) || !invalidated.is_empty() || reads.is_under_way(&who) {
                        if reads.want(&who, now) {
                            spawn_read(&conn, &tx, &outside, who);
                        }
                    } else if matches!(applied, Applied::Moved) {
                        position_wanted = Some(who);
                    }
                }
            }
            Event::Seeked(owner, us, at) => {
                let applied = model.seeked(&owner, us, at);
                if let Some(who) = model.who(&owner)
                    && (matches!(applied, Applied::ReadAgain) || reads.is_under_way(&who))
                    && reads.want(&who, Instant::now())
                {
                    spawn_read(&conn, &tx, &outside, who);
                }
            }
            Event::Read(who, props) => {
                let ended = reads.ended(&who, Instant::now());
                was_read = ended.is_for_artwork.then_some(props.is_some());
                let is_news = !starting.remove(&who);
                // Not of a player that has gone, nor taken for another on its connection since.
                if model.is_kept(&who) {
                    match props {
                        Some((app, player, at)) => model.read(&who.owner, app, &player, is_news, at),
                        None => {
                            eprintln!("kit-system: player: a player did not answer in {} s; left out until it changes", CALL_LIMIT.as_secs());
                            model.position_not_read(&who.owner);
                        }
                    }
                }
                if ended.is_again {
                    spawn_read(&conn, &tx, &outside, who);
                }
            }
            Event::Position(who, count, got) => {
                reading_position.remove(&who);
                let is_stale = stale_position.remove(&who);
                if model.is_kept(&who) {
                    if !is_stale {
                        model.position_read(&who.owner, count, got);
                    } else if let Some(count) = model.position_count(&who.owner) {
                        reading_position.insert(who.clone());
                        spawn_read_position(&conn, &tx, who, count);
                    }
                }
            }
            // A player says where it is once it has gone there (`Seeked`). One that has not is asked.
            Event::Called(id, result) => {
                position_wanted = writes.called(id, result).filter(|(who, count)| model.is_kept(who) && model.position_count(&who.owner) == Some(*count)).map(|(who, _)| who);
            }
            Event::Artwork(answer) => asker.ended(answer, Instant::now()),
            Event::Input(line) => match artwork::is_watched(&line) {
                Some(is_watched) => {
                    is_artwork_watched = is_watched;
                    last_artwork = None;
                }
                None => writes.take(&line, &model),
            },
        }
        if let Some(who) = position_wanted {
            if reading_position.contains(&who) {
                stale_position.insert(who);
            } else if let Some(count) = model.position_count(&who.owner) {
                reading_position.insert(who.clone());
                spawn_read_position(&conn, &tx, who, count);
            }
        }
        match was_read {
            Some(true) => asker.was_read(Instant::now()),
            None if model.song() != song => asker.said_another(),
            _ => {}
        }
    }
}

/// Before there is a bus: what the app has been told, and whether it watches the artwork.
#[derive(Default)]
struct BeforeBus {
    state: Option<&'static str>,
    is_artwork_watched: bool,
}

impl BeforeBus {
    /// Does `work`, and answers the app meanwhile: with no player to be known, a watch of the
    /// artwork is told that there is no service, and each write is unavailable. What the bus of a
    /// try that failed had still sent is passed over.
    async fn during<T>(&mut self, work: impl Future<Output = T>, rx: &mut UnboundedReceiver<Event>) -> T {
        let mut work = std::pin::pin!(work);
        loop {
            let done = async { Err(work.as_mut().await) };
            match futures_lite::future::or(done, async { Ok(rx.recv().await) }).await {
                Err(done) => return done,
                Ok(Some(Event::Input(line))) => match artwork::is_watched(&line) {
                    Some(is_watched) => {
                        self.is_artwork_watched = is_watched;
                        self.say_no_artwork();
                    }
                    None => {
                        let id = serde_json::from_slice::<Json>(&line).ok().and_then(|o| o["id"].as_u64());
                        lines::send(&answer(id, json!({ "result": "unavailable" })));
                    }
                },
                Ok(_) => {}
            }
        }
    }

    /// A try failed: said when it is news.
    fn failed(&mut self, state: &'static str) {
        let is_first = self.state.is_none();
        if self.state.replace(state) != Some(state) {
            lines::send(&json!({ "source": SOURCE, "state": state }));
        }
        if is_first {
            self.say_no_artwork();
        }
    }

    /// Not before the source itself has said anything.
    fn say_no_artwork(&self) {
        if self.is_artwork_watched && self.state.is_some() {
            lines::send(&json!({ "source": artwork::SOURCE, "state": "noService" }));
        }
    }
}

/// One try: the session bus, followed, with the task that hears it. The task is the last step: no
/// signal comes on the channel before this is done.
async fn connect(tx: &UnboundedSender<Event>) -> Result<(Connection, JoinHandle<()>), Failure> {
    let conn = bus::connection("session bus", Connection::session()).await?;
    let listener = bus::step("subscribe", subscribe(&conn, tx)).await?;
    Ok((conn, listener))
}

/// The names of the namespace now, with their owners.
async fn players_now(conn: &Connection) -> zbus::Result<Vec<(String, String)>> {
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
    Ok(found)
}

fn is_player_name(name: &str) -> bool {
    name.strip_prefix(PREFIX).is_some_and(|rest| rest.starts_with('.') && rest.len() > 1)
}

/// The names of the namespace changing owner, and every player's change of properties, on the
/// loop's channel. Subscribed before the first read, so that a change between the two is not
/// lost. The bus filters both, so that the bus's other traffic never wakes the helper.
async fn subscribe(conn: &Connection, tx: &UnboundedSender<Event>) -> zbus::Result<JoinHandle<()>> {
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
    let seeks = MatchRule::builder()
        .msg_type(MessageType::Signal)
        .interface(PLAYER_INTERFACE)?
        .member("Seeked")?
        .path(PATH)?
        .build();
    let owners = MessageStream::for_match_rule(owners, conn, Some(64)).await?;
    let changes = MessageStream::for_match_rule(changes, conn, Some(256)).await?;
    let seeks = MessageStream::for_match_rule(seeks, conn, Some(256)).await?;
    let tx = tx.clone();
    Ok(tokio::spawn(async move {
        let mut events = owners.or(changes).or(seeks);
        while let Some(m) = events.next().await {
            let Ok(m) = m else { continue };
            let header = m.header();
            let member = header.member().map(|n| n.as_str().to_string());
            let event = if member.as_deref() == Some("NameOwnerChanged") {
                m.body().deserialize::<(String, String, String)>().ok().map(|(n, o, w)| Event::Owner(n, o, w))
            } else if member.as_deref() == Some("Seeked") {
                // Heard now: the position is as of this moment, to the nearest the helper can know.
                let at = Instant::now();
                let sender = header.sender().map(|s| s.to_string());
                sender.zip(m.body().deserialize::<i64>().ok()).map(|(s, us)| Event::Seeked(s, us, at))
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
    }))
}

/// Reads a player whole, in a task of its own with its bound, so that a player that never answers
/// holds up nobody.
fn spawn_read(conn: &Connection, tx: &UnboundedSender<Event>, outside: &Arc<Outside>, who: Who) {
    let conn = conn.clone();
    let tx = tx.clone();
    let outside = Arc::clone(outside);
    tokio::spawn(async move {
        let read = tokio::time::timeout(CALL_LIMIT, async {
            let reply = conn
                .call_method(Some(who.owner.as_str()), PATH, Some("org.freedesktop.DBus.Properties"), "GetAll", &(PLAYER_INTERFACE,))
                .await?;
            // The position in it is as of its answer.
            let at = Instant::now();
            let player: HashMap<String, OwnedValue> = reply.body().deserialize()?;
            // Asked of the bus, not of the player. One whose app is not known is still a player.
            let app = Process::behind(&conn, &who.owner).await.ok().and_then(|p| p.app(outside.group_of, &outside.units));
            zbus::Result::Ok((app, player, at))
        })
        .await;
        let props = match read {
            Ok(Ok(props)) => Some(props),
            Ok(Err(e)) => {
                eprintln!("kit-system: player: cannot read a player: {}", words_of(&e));
                None
            }
            Err(_) => None,
        };
        let _ = tx.send(Event::Read(who, props));
    });
}

/// Reads a player's position alone, in a task of its own with its bound. `count` is the count of
/// its position's changes when sent: an answer that comes after another change is dropped.
fn spawn_read_position(conn: &Connection, tx: &UnboundedSender<Event>, who: Who, count: u64) {
    let conn = conn.clone();
    let tx = tx.clone();
    tokio::spawn(async move {
        let call = conn.call_method(Some(who.owner.as_str()), PATH, Some("org.freedesktop.DBus.Properties"), "Get", &(PLAYER_INTERFACE, "Position"));
        let got = match tokio::time::timeout(CALL_LIMIT, call).await {
            Ok(Ok(reply)) => {
                let at = Instant::now();
                reply.body().deserialize::<OwnedValue>().ok().map(|v| (v, at))
            }
            // A player that has no position to give: not known, and said by nothing else.
            Ok(Err(_)) => None,
            Err(_) => {
                eprintln!("kit-system: player: a player did not give its position in {} s", CALL_LIMIT.as_secs());
                None
            }
        };
        let _ = tx.send(Event::Position(who, count, got));
    });
}

/// A line to the app, with the position it carries forward to the moment it is written.
#[derive(Debug)]
pub struct Line {
    json: Json,
    position: Option<Carried>,
}

/// A position read: where (microseconds), when, how fast it moves from there, and where it stops.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Carried {
    us: i64,
    at: Instant,
    rate: f64,
    most: i64,
}

impl Line {
    /// What tells two lines apart: the position as read, not as carried, so that a line held still
    /// is the same line.
    fn key(&self) -> String {
        format!("{}{:?}", self.json, self.position)
    }

    /// The line as written at `now`.
    pub fn at(&self, now: Instant) -> Json {
        let mut json = self.json.clone();
        if let Some(c) = self.position {
            json["value"]["position"] = json!({ "seconds": seconds(carry(c.us, c.at, c.rate, now, c.most)), "rate": c.rate });
        }
        json
    }
}

/// Where a position read at `at` is at `now`, moving at `rate`, kept within 0 to `most`.
fn carry(us: i64, at: Instant, rate: f64, now: Instant, most: i64) -> i64 {
    let moved = now.saturating_duration_since(at).as_micros() as f64 * rate;
    ((us as f64 + moved).round() as i64).clamp(0, most)
}

/// Microseconds as seconds, to the millisecond.
fn seconds(us: i64) -> f64 {
    (us as f64 / 1000.0).round() / 1000.0
}

/// The lines to the app, at most one each LINE_GAP: a value that comes sooner waits for the gap's
/// end, and a later one replaces it. So no change waits longer than the gap.
#[derive(Default)]
struct Throttle {
    last: String,
    sent_at: Option<Instant>,
    waiting: Option<Line>,
    due: Option<Instant>,
}

impl Throttle {
    fn offer(&mut self, line: Line, now: Instant) {
        if line.key() == self.last {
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

    fn send(&mut self, line: Line, now: Instant) {
        lines::send(&line.at(now));
        self.last = line.key();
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
    /// To a place, in microseconds, in the song of this number.
    Seek { track: u64, us: i64 },
}

impl Action {
    fn method(self) -> &'static str {
        match self {
            Action::Play => "Play",
            Action::Pause => "Pause",
            Action::Next => "Next",
            Action::Previous => "Previous",
            Action::Seek { .. } => "SetPosition",
        }
    }

    fn is_skip(self) -> bool {
        matches!(self, Action::Next | Action::Previous)
    }

    /// Whether it goes, still waiting, when `later` is pressed: the last play or pause is the one
    /// meant, and the last place. Skips count.
    fn is_replaced_by(self, later: Action) -> bool {
        use Action::{Pause, Play, Seek};
        matches!((self, later), (Play | Pause, Play | Pause) | (Seek { .. }, Seek { .. }))
    }

    /// Whether it was pressed on this player, and for a place, on the song it is at.
    fn is_for(self, player: u64, now: &Player) -> bool {
        player == now.id && !matches!(self, Action::Seek { track, .. } if track != now.song)
    }
}

/// The call under way, and for a place in a track, whose, with the count of its position's changes
/// as the call was sent.
struct Running {
    id: u64,
    seek: Option<(Who, u64)>,
}

/// The writes: one call at a time, the others waiting in order.
#[derive(Default)]
struct Writes {
    /// The player shown when the waiting writes were pressed.
    shown: Option<u64>,
    running: Option<Running>,
    waiting: VecDeque<(u64, Action, u64)>,
}

impl Writes {
    /// A write from the app: checked, then waiting. A waiting one is replaced by a later one of its
    /// kind; skips count, up to MAX_SKIPS waiting.
    fn take(&mut self, line: &[u8], model: &Model) {
        let (id, action, player) = match parse_write(line) {
            Ok(w) => w,
            Err((id, result)) => return lines::send(&answer(id, result)),
        };
        let Some((_, shown)) = model.shown() else {
            return lines::send(&answer(Some(id), json!({ "result": "unavailable" })));
        };
        if !action.is_for(player, shown) {
            return lines::send(&answer(Some(id), json!({ "result": "superseded" })));
        }
        if !action.is_skip() {
            if let Some(i) = self.waiting.iter().position(|w| w.1.is_replaced_by(action)) {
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
            let Some((owner, p)) = model.shown().filter(|(_, p)| action.is_for(player, p)) else {
                lines::send(&answer(Some(id), json!({ "result": "superseded" })));
                continue;
            };
            let (can, what) = match action {
                Action::Play => (p.can[0], "play"),
                Action::Pause => (p.can[1], "pause"),
                Action::Next => (p.can[2], "go to the next item"),
                Action::Previous => (p.can[3], "go to the previous item"),
                Action::Seek { .. } => (p.can_seek(), "go to a place in its track"),
            };
            if !can {
                lines::send(&answer(Some(id), json!({ "result": "refused", "detail": format!("the player cannot {what} now") })));
                continue;
            }
            // Past the end the interface has a player do nothing: its end is the furthest place.
            let place = match (action, &p.track_id) {
                (Action::Seek { us, .. }, Some(track)) => Some((track.clone(), us.min(p.most()))),
                _ => None,
            };
            let who = Who { owner: owner.to_string(), id: p.id };
            self.running = Some(Running { id, seek: place.is_some().then(|| (who, p.position_count)) });
            let conn = conn.clone();
            let tx = tx.clone();
            let owner = owner.to_string();
            tokio::spawn(async move {
                let (to, interface) = (Some(owner.as_str()), Some(PLAYER_INTERFACE));
                let call = async {
                    match &place {
                        Some((track, us)) => conn.call_method(to, PATH, interface, action.method(), &(track, us)).await,
                        None => conn.call_method(to, PATH, interface, action.method(), &()).await,
                    }
                };
                let result = match tokio::time::timeout(CALL_LIMIT, call).await {
                    Ok(Ok(_)) => json!({ "result": "done" }),
                    Ok(Err(zbus::Error::MethodError(name, words, _))) if !is_gone(name.as_str()) => {
                        let words = words.as_deref().and_then(|w| clean(w, MAX_DETAIL)).unwrap_or_else(|| name.to_string());
                        json!({ "result": "refused", "detail": words })
                    }
                    Ok(Err(e)) => {
                        eprintln!("kit-system: player: a call to the player failed: {}", words_of(&e));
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

    /// A call ended: its answer to the app. For a place in a track that the player took, whose, with
    /// the count of its position's changes as it was asked.
    fn called(&mut self, id: u64, result: Json) -> Option<(Who, u64)> {
        let running = self.running.take_if(|r| r.id == id)?;
        let is_done = result["result"] == "done";
        lines::send(&answer(Some(id), result));
        running.seek.filter(|_| is_done)
    }
}

/// The bus's errors for a player that has gone: not a refusal of the player's own.
fn is_gone(name: &str) -> bool {
    matches!(name, "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner" | "org.freedesktop.DBus.Error.NoReply")
}

/// A failed call's words for the log: they can be the player's own, so they are one line, with no
/// control character, and cut.
fn words_of(e: &zbus::Error) -> String {
    clean(&e.to_string(), MAX_DETAIL).unwrap_or_default()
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
        Some("seek") => {
            let track = o["value"]["track"].as_u64().ok_or_else(|| invalid("a place names the song it was pressed on"))?;
            let seconds = o["value"]["seconds"].as_f64().filter(|s| *s >= 0.0).ok_or_else(|| invalid("a place is 0 seconds or more"))?;
            Action::Seek { track, us: ((seconds * 1e6).round() as i64).min(MAX_SPAN_US) }
        }
        _ => return Err(invalid("the action is play, pause, next, previous or seek")),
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
    /// The id of the app behind it, where that is certain.
    app: Option<String>,
    title: Option<String>,
    artist: Option<String>,
    status: Status,
    /// Play, pause, next, previous, seek.
    can: [bool; 5],
    /// When it was last seen to start playing (a count, larger is later).
    started: Option<u64>,
    /// The number the app is given for its song, and what the song is (kit_artwork::song), once it
    /// is read.
    song: u64,
    song_identity: Option<Digest>,
    /// The player's own id of its track, which a call for a place in it gives back.
    track_id: Option<OwnedObjectPath>,
    artwork: Option<Address>,
    /// What its last change said of them.
    said: Option<Said>,
    /// Microseconds, as believed.
    length: Option<i64>,
    /// As believed: 1 for any other.
    rate: f64,
    position: Position,
    /// The changes to its position, counted: a read sent before one is not taken after it.
    position_count: u64,
}

/// What a player says of its song in a change, to tell one said again from news.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Said {
    song: Digest,
    artwork: Option<Address>,
    length: Option<i64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Position {
    #[default]
    Unknown,
    /// Microseconds, as read at that moment.
    At(i64, Instant),
    /// A new track, its position being read since then: the line waits for it, a gap at most.
    Reading(Instant),
}

enum Applied {
    Done,
    /// Done, and the position is to be read.
    Moved,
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
    counts: Counts,
}

/// What is counted over all players: larger is later.
#[derive(Default)]
struct Counts {
    start: u64,
    song: u64,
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
        self.players.insert(owner.to_string(), Player { id: self.next_id, names: BTreeSet::from([name.to_string()]), rate: 1.0, ..Player::default() });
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
    /// `at`: when the player's properties were answered.
    fn read(&mut self, owner: &str, app: Option<String>, player: &HashMap<String, OwnedValue>, is_news: bool, at: Instant) {
        let Some(p) = self.players.get_mut(owner) else { return };
        p.is_read = true;
        p.app = app;
        Self::set_player(p, player, &mut self.counts, is_news, Some(at), at);
    }

    /// `now`: when the change came.
    fn apply(&mut self, owner: &str, interface: &str, values: &HashMap<String, OwnedValue>, now: Instant) -> Applied {
        let Some(p) = self.players.get_mut(owner) else { return Applied::Ignored };
        if !p.is_read {
            return Applied::ReadAgain;
        }
        match interface {
            PLAYER_INTERFACE => {
                if Self::set_player(p, values, &mut self.counts, true, None, now) {
                    return Applied::Moved;
                }
            }
            _ => return Applied::Ignored,
        }
        Applied::Done
    }

    /// A seek, heard at `at`: believed as a read position is.
    fn seeked(&mut self, owner: &str, us: i64, at: Instant) -> Applied {
        let Some(p) = self.players.get_mut(owner) else { return Applied::Ignored };
        if !p.is_read {
            return Applied::ReadAgain;
        }
        p.position = believed_position(us, p.length).map_or(Position::Unknown, |us| Position::At(us, at));
        p.position_count += 1;
        Applied::Done
    }

    /// The count of a kept player's position's changes, to send with a read of it.
    fn position_count(&self, owner: &str) -> Option<u64> {
        self.players.get(owner).map(|p| p.position_count)
    }

    /// A position read, sent when the count was `count`: taken if nothing changed it since.
    fn position_read(&mut self, owner: &str, count: u64, got: Option<(OwnedValue, Instant)>) {
        let Some(p) = self.players.get_mut(owner) else { return };
        if p.position_count != count {
            return;
        }
        p.position = got
            .and_then(|(v, at)| integer(&v).and_then(|us| believed_position(us, p.length)).map(|us| Position::At(us, at)))
            .unwrap_or(Position::Unknown);
        p.position_count += 1;
    }

    /// A read whole that did not answer: a new track's position is not waited for any longer.
    fn position_not_read(&mut self, owner: &str) {
        if let Some(p) = self.players.get_mut(owner)
            && matches!(p.position, Position::Reading(_))
        {
            p.position = Position::Unknown;
            p.position_count += 1;
        }
    }

    /// What a player's own interface says, all of it (`read_at`: when it was answered) or the part
    /// that changed (at `now`). What is left out of all of it is not there; what is left out of a
    /// change is as it was. True when its position is to be read: a new track, or a change of its
    /// state or rate.
    fn set_player(p: &mut Player, values: &HashMap<String, OwnedValue>, counts: &mut Counts, may_start: bool, read_at: Option<Instant>, now: Instant) -> bool {
        let (status_before, rate_before) = (p.status, p.moving_rate());
        let track_before = (p.song_identity, p.length);
        let is_said = |key: &str| read_at.is_some() || values.contains_key(key);
        if is_said("PlaybackStatus") {
            let status = match values.get("PlaybackStatus").and_then(string).as_deref() {
                Some("Playing") => Status::Playing,
                Some("Paused") => Status::Paused,
                Some("Stopped") => Status::Stopped,
                _ => Status::Unknown,
            };
            if status == Status::Playing && p.status != Status::Playing && may_start {
                counts.start += 1;
                p.started = Some(counts.start);
            }
            p.status = status;
        }
        if is_said("Metadata") {
            let metadata = values.get("Metadata").and_then(dict).unwrap_or_default();
            let title = text(&metadata, "xesam:title", MAX_TEXT);
            let said = Said {
                song: song(&metadata),
                artwork: Address::of(&metadata),
                length: metadata.get("mpris:length").and_then(number).and_then(believed_length),
            };
            // A player can leave out of its changes what it answers when read. Then a change that
            // says the same as its last one is no news, and takes nothing from what was read since.
            // It is news if the title is another by now: the player went on with no word of it, and
            // has come back.
            let last = if read_at.is_some() { None } else { p.said.replace(said) };
            let is_same = last.is_some_and(|last| last.song == said.song) && title == p.title;
            if !is_same {
                p.title = title;
                p.artist = metadata.get("xesam:artist").and_then(|a| {
                    let names: Vec<String> = match strings(a) {
                        Some(list) => list.iter().filter_map(|s| clean(s, MAX_TEXT)).collect(),
                        None => string(a).and_then(|s| clean(&s, MAX_TEXT)).into_iter().collect(),
                    };
                    clean(&names.join(", "), MAX_TEXT)
                });
                if p.song_identity != Some(said.song) {
                    counts.song += 1;
                    (p.song, p.song_identity) = (counts.song, Some(said.song));
                    p.track_id = metadata.get("mpris:trackid").and_then(track_id);
                }
            }
            if !is_same || last.is_none_or(|last| last.artwork != said.artwork) {
                p.artwork = said.artwork;
            }
            if !is_same || last.is_none_or(|last| last.length != said.length) {
                p.length = said.length;
            }
        }
        if is_said("Rate") {
            p.rate = values.get("Rate").map_or(1.0, believed_rate);
        }
        let can_control = values.get("CanControl").and_then(boolean);
        for (i, key) in ["CanPlay", "CanPause", "CanGoNext", "CanGoPrevious", "CanSeek"].iter().enumerate() {
            if is_said(key) {
                p.can[i] = values.get(*key).and_then(boolean) == Some(true);
            }
        }
        if can_control == Some(false) {
            p.can = [false; 5];
        }

        // A read whole says the position with the rest. A change never does (the interface does
        // not signal it as it moves): a position in one is passed over.
        if let Some(at) = read_at {
            p.position = values
                .get("Position")
                .and_then(integer)
                .and_then(|us| believed_position(us, p.length))
                .map_or(Position::Unknown, |us| Position::At(us, at));
            p.position_count += 1;
            return false;
        }
        if (p.song_identity, p.length) != track_before {
            // Never the last track's: none until its own is read.
            if !matches!(p.position, Position::Reading(_)) {
                p.position = Position::Reading(now);
            }
            p.position_count += 1;
            return true;
        }
        if p.status != status_before || p.moving_rate() != rate_before {
            // Where it was at the change, as near as known, until it is read.
            if let Position::At(us, at) = p.position {
                p.position = Position::At(carry(us, at, rate_before, now, p.most()), now);
            }
            p.position_count += 1;
            return true;
        }
        false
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

    /// The player kept under this unique name.
    fn who(&self, owner: &str) -> Option<Who> {
        self.players.get(owner).map(|p| Who { owner: owner.to_string(), id: p.id })
    }

    /// Whether it is still that one: a player that left and came back is another.
    fn is_kept(&self, who: &Who) -> bool {
        self.players.get(&who.owner).is_some_and(|p| p.id == who.id)
    }

    fn shown_id(&self) -> Option<u64> {
        self.shown().map(|(_, p)| p.id)
    }

    /// The song shown, with its picture's address; none while what is shown is not known.
    fn song(&self) -> Option<(Song, Option<Address>)> {
        let (owner, p) = self.shown()?;
        let identity = p.song_identity?;
        (!self.is_incomplete() || p.status == Status::Playing)
            .then(|| (Song { owner: owner.to_string(), player: p.id, track: p.song, identity }, p.artwork))
    }

    /// Players there that the source has not read: past the cap, or not answering.
    fn is_incomplete(&self) -> bool {
        !self.not_kept.is_empty() || self.players.values().any(|p| !p.is_read)
    }

    /// The line now; or, while the player shown has a new track whose position is being read, the
    /// moment until which the line waits for it (a gap at most; then it goes with no position).
    pub fn line(&self, now: Instant) -> Result<Line, Instant> {
        let shown = self.shown().map(|(_, p)| p);
        if self.is_incomplete() && shown.is_none_or(|p| p.status != Status::Playing) {
            return Ok(Line { json: json!({ "source": SOURCE, "state": "unknown" }), position: None });
        }
        let mut position = None;
        let value = match shown {
            None => json!({
                "isPresent": false, "player": null, "track": null, "appId": null, "title": null, "artist": null, "state": null,
                "canPlay": false, "canPause": false, "canGoNext": false, "canGoPrevious": false, "canSeek": false,
                "length": null, "position": null,
            }),
            Some(p) => {
                match p.position {
                    Position::Reading(since) if now < since + LINE_GAP => return Err(since + LINE_GAP),
                    Position::At(us, at) => position = Some(Carried { us, at, rate: p.moving_rate(), most: p.most() }),
                    _ => {}
                }
                json!({
                    "isPresent": true,
                    "player": p.id,
                    "track": p.song,
                    "appId": p.app,
                    "title": p.title,
                    "artist": p.artist,
                    "state": match p.status {
                        Status::Playing => json!("playing"),
                        Status::Paused => json!("paused"),
                        Status::Stopped => json!("stopped"),
                        Status::Unknown => Json::Null,
                    },
                    "canPlay": p.can[0], "canPause": p.can[1], "canGoNext": p.can[2], "canGoPrevious": p.can[3], "canSeek": p.can_seek(),
                    "length": p.length.map(seconds),
                    // Written with the line (Line::at), carried to that moment.
                    "position": null,
                })
            }
        };
        Ok(Line { json: json!({ "source": SOURCE, "state": "value", "value": value }), position })
    }
}

impl Player {
    /// How fast its position moves: its rate while it plays, else 0.
    fn moving_rate(&self) -> f64 {
        if self.status == Status::Playing { self.rate } else { 0.0 }
    }

    /// Whether it can be asked for a place: it says so, of a track with an id and an end.
    fn can_seek(&self) -> bool {
        self.can[4] && self.track_id.is_some() && self.length.is_some()
    }

    /// The furthest its position goes: the length, or a week with none.
    fn most(&self) -> i64 {
        self.length.unwrap_or(MAX_SPAN_US)
    }
}

/// A length, in microseconds, if it is believed: more than 0, at most a week.
fn believed_length(us: i64) -> Option<i64> {
    (us > 0 && us <= MAX_SPAN_US).then_some(us)
}

/// A position, in microseconds, if it is believed: not negative, at most a week, and no more than
/// a little past the length (then as the length).
fn believed_position(us: i64, length: Option<i64>) -> Option<i64> {
    let most = length.unwrap_or(MAX_SPAN_US);
    let limit = length.map_or(MAX_SPAN_US, |l| l + PAST_LENGTH_US);
    (0..=limit).contains(&us).then(|| us.min(most))
}

/// A rate, as believed: a number from 0.1 to 10, else 1.
fn believed_rate(v: &OwnedValue) -> f64 {
    match &**v {
        Value::F64(r) if RATES.contains(r) => *r,
        _ => 1.0,
    }
}

/// A whole number of the interface's (a 64-bit integer, or a player's smaller or unsigned one).
fn integer(v: &OwnedValue) -> Option<i64> {
    fn of(v: &Value) -> Option<i64> {
        match v {
            Value::I64(n) => Some(*n),
            Value::U64(n) => i64::try_from(*n).ok(),
            Value::I32(n) => Some(i64::from(*n)),
            Value::U32(n) => Some(i64::from(*n)),
            Value::I16(n) => Some(i64::from(*n)),
            Value::U16(n) => Some(i64::from(*n)),
            Value::U8(n) => Some(i64::from(*n)),
            Value::Value(inner) => of(inner),
            _ => None,
        }
    }
    of(v)
}

/// A number: a whole one, or a finite one with a fraction (some players send the length so),
/// rounded. Anything else, text included, is not one.
fn number(v: &OwnedValue) -> Option<i64> {
    match &**v {
        Value::F64(n) if n.is_finite() && n.abs() < 9.0e18 => Some(n.round() as i64),
        _ => integer(v),
    }
}

fn string(v: &OwnedValue) -> Option<String> {
    match &**v {
        Value::Str(s) => Some(s.as_str().to_string()),
        _ => None,
    }
}

/// A track's id, if it can be given back to its player: an object path, which some send as text.
fn track_id(v: &OwnedValue) -> Option<OwnedObjectPath> {
    let id = match &**v {
        Value::ObjectPath(id) => id.as_str(),
        Value::Str(id) => id.as_str(),
        _ => return None,
    };
    Some(id).filter(|id| id.len() <= MAX_TRACK_ID && *id != NO_TRACK).and_then(|id| OwnedObjectPath::try_from(id).ok())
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

    fn app(name: &str) -> Option<String> {
        Some(format!("org.example.{name}"))
    }

    fn add(m: &mut Model, n: &str, status: &str, is_news: bool) {
        assert!(m.name_owned(&format!("{PREFIX}.{n}"), &format!(":1.{n}")));
        m.read(&format!(":1.{n}"), app(n), &player(status, &format!("{n} song")), is_news, Instant::now());
    }

    /// The line as written now.
    fn line(m: &Model) -> Json {
        let now = Instant::now();
        m.line(now).unwrap().at(now)
    }

    /// A player's properties with a track of `length`, at `position`, at `rate`.
    fn track(status: &str, title: &str, length: Option<Value<'static>>, position: Option<Value<'static>>, rate: Option<Value<'static>>) -> HashMap<String, OwnedValue> {
        let mut props = player(status, title);
        let mut metadata = dict(&props["Metadata"]).unwrap();
        metadata.insert("mpris:trackid".to_string(), owned(Value::from(zbus::zvariant::ObjectPath::try_from(format!("/track/{}", title.len())).unwrap())));
        if let Some(l) = length {
            metadata.insert("mpris:length".to_string(), owned(l));
        }
        props.insert("Metadata".to_string(), owned(Value::from(metadata)));
        if let Some(p) = position {
            props.insert("Position".to_string(), owned(p));
        }
        if let Some(r) = rate {
            props.insert("Rate".to_string(), owned(r));
        }
        props
    }

    fn one(m: &mut Model, props: &HashMap<String, OwnedValue>, at: Instant) {
        assert!(m.name_owned(&format!("{PREFIX}.a"), ":1.a"));
        m.read(":1.a", app("a"), props, false, at);
    }

    fn status(s: &str) -> HashMap<String, OwnedValue> {
        HashMap::from([("PlaybackStatus".to_string(), owned(Value::from(s.to_string())))])
    }

    #[test]
    fn no_player_is_a_value() {
        let m = Model::default();
        assert_eq!(line(&m)["value"]["isPresent"], json!(false));
    }

    #[test]
    fn one_player_whole() {
        let mut m = Model::default();
        add(&mut m, "a", "Paused", false);
        assert_eq!(
            line(&m)["value"],
            json!({ "isPresent": true, "player": 1, "track": 1, "appId": "org.example.a", "title": "a song", "artist": "One, Two", "state": "paused",
                    "canPlay": true, "canPause": true, "canGoNext": false, "canGoPrevious": true, "canSeek": false, "length": null, "position": null })
        );
    }

    #[test]
    fn what_a_read_whole_leaves_out_is_not_there() {
        let t0 = Instant::now();
        let mut m = Model::default();
        let mut whole = track("Playing", "x", Some(Value::from(200_000_000i64)), Some(Value::from(5_000_000i64)), Some(Value::from(2.0f64)));
        let mut metadata = dict(&whole["Metadata"]).unwrap();
        metadata.insert("mpris:artUrl".to_string(), owned(Value::from("data:,a")));
        whole.insert("Metadata".to_string(), owned(Value::from(metadata)));
        one(&mut m, &whole, t0);
        let before = line(&m)["value"].clone();
        assert_eq!((before["title"].clone(), before["canPlay"].clone(), m.song().is_some_and(|(_, a)| a.is_some())), (json!("x"), json!(true), true));
        // A change that leaves them out leaves them as they were.
        m.apply(":1.a", PLAYER_INTERFACE, &status("Paused"), t0);
        assert_eq!((line(&m)["value"]["title"].clone(), m.song().is_some_and(|(_, a)| a.is_some())), (json!("x"), true));
        // All of it, with the state alone: no song, and not the last one's anything.
        m.read(":1.a", app("a"), &status("Playing"), true, t0);
        let after = line(&m)["value"].clone();
        for field in ["title", "artist", "length", "position"] {
            assert_eq!(after[field], Json::Null, "{field}");
        }
        for field in ["canPlay", "canPause", "canGoNext", "canGoPrevious", "canSeek"] {
            assert_eq!(after[field], json!(false), "{field}");
        }
        assert_ne!(after["track"], before["track"]);
        assert!(m.song().is_some_and(|(_, a)| a.is_none()));
        // Its rate too: 1, not the last one said.
        m.read(":1.a", app("a"), &HashMap::from([("PlaybackStatus".to_string(), owned(Value::from("Playing".to_string()))), ("Position".to_string(), owned(Value::from(0i64)))]), true, t0);
        assert_eq!(m.line(t0).unwrap().at(t0)["value"]["position"], json!({ "seconds": 0.0, "rate": 1.0 }));
        // And its state.
        m.read(":1.a", app("a"), &HashMap::new(), true, t0);
        assert_eq!(line(&m)["value"]["state"], Json::Null);
    }

    #[test]
    fn a_song_is_told_from_another_by_all_that_is_said_of_it() {
        let mut m = Model::default();
        let long = "x".repeat(MAX_TEXT);
        let song = |id: &str, title: &str| {
            let metadata = HashMap::from([
                ("mpris:trackid".to_string(), owned(Value::from(id.to_string()))),
                ("xesam:title".to_string(), owned(Value::from(title.to_string()))),
            ]);
            HashMap::from([("Metadata".to_string(), owned(Value::from(metadata)))])
        };
        // The same text on the bar, and another song each time but the last.
        let songs = [song(&format!("{long}1"), "A"), song(&format!("{long}2"), "A"), song("i", &format!("{long}1")), song("i", &format!("{long}2")), song("i", &format!("{long}2"))];
        let mut tracks = Vec::new();
        for (i, song) in songs.iter().enumerate() {
            if i == 0 {
                one(&mut m, song, Instant::now());
            } else {
                // Another song's position is another too: never the last one's.
                let applied = m.apply(":1.a", PLAYER_INTERFACE, song, Instant::now());
                assert_eq!(matches!(applied, Applied::Moved), i < 4, "{i}");
            }
            tracks.push(m.song().unwrap().0.track);
        }
        assert_eq!(tracks, [1, 2, 3, 4, 4]);
    }

    #[test]
    fn a_change_said_again_takes_nothing_from_what_was_read_since() {
        // Long enough ago for no line to wait for a position.
        let t0 = Instant::now() - Duration::from_secs(1);
        let mut m = Model::default();
        // Its changes have the title alone; read, it has the artists, the track's id and the length too.
        let change = |title: &str| {
            let metadata = HashMap::from([("xesam:title".to_string(), owned(Value::from(title.to_string())))]);
            HashMap::from([("Metadata".to_string(), owned(Value::from(metadata)))])
        };
        let whole = |title: &str| track("Playing", title, Some(Value::from(200_000_000i64)), Some(Value::from(0i64)), None);
        let shown = |m: &Model| {
            let v = line(m)["value"].clone();
            ["title", "artist", "length", "track"].map(|field| v[field].clone())
        };
        one(&mut m, &whole("x"), t0);
        let read = shown(&m);
        m.apply(":1.a", PLAYER_INTERFACE, &change("x"), t0);
        let said = shown(&m);
        assert_eq!((&said[0], &said[1], &said[2]), (&json!("x"), &Json::Null, &Json::Null), "news, the first time");
        m.read(":1.a", app("a"), &whole("x"), true, t0);
        let again = shown(&m);
        assert_eq!(again[..3], read[..3]);
        assert!(matches!(m.apply(":1.a", PLAYER_INTERFACE, &change("x"), t0), Applied::Done));
        assert_eq!(shown(&m), again, "said again: the same song, by its number too");
        // Another is news, and so is the first after it.
        for title in ["y", "x"] {
            assert!(matches!(m.apply(":1.a", PLAYER_INTERFACE, &change(title), t0), Applied::Moved));
            assert_eq!(shown(&m)[..2], [json!(title), Json::Null]);
        }
        // Read on another song it had not said, then back on the one it said last.
        m.read(":1.a", app("a"), &whole("other"), true, t0);
        assert_eq!(shown(&m)[0], json!("other"));
        m.apply(":1.a", PLAYER_INTERFACE, &change("x"), t0);
        assert_eq!(shown(&m)[0], json!("x"));
    }

    #[test]
    fn a_player_that_comes_back_on_its_connection_is_another() {
        let mut m = Model::default();
        add(&mut m, "a", "Paused", false);
        let before = m.who(":1.a").expect("a player");
        // A second name, and one of the two lost: the same player.
        assert!(!m.name_owned(&format!("{PREFIX}.a.instance1"), ":1.a"));
        m.name_lost(&format!("{PREFIX}.a"), ":1.a");
        assert!(m.is_kept(&before));
        // The last one lost, and one taken again: another, not read yet.
        m.name_lost(&format!("{PREFIX}.a.instance1"), ":1.a");
        assert!(!m.is_kept(&before) && m.who(":1.a").is_none());
        assert!(m.name_owned(&format!("{PREFIX}.a"), ":1.a"));
        assert!(!m.is_kept(&before) && m.who(":1.a").is_some_and(|now| now.id != before.id));
        assert_eq!(line(&m)["state"], "unknown");
    }

    #[test]
    fn the_last_to_start_playing_is_shown_and_the_next_when_it_goes() {
        let mut m = Model::default();
        add(&mut m, "b", "Playing", false);
        add(&mut m, "a", "Paused", false);
        // None seen to start: the first playing one.
        assert_eq!(line(&m)["value"]["appId"], json!("org.example.b"));
        let play = HashMap::from([("PlaybackStatus".to_string(), owned(Value::from("Playing".to_string())))]);
        m.apply(":1.a", PLAYER_INTERFACE, &play, Instant::now());
        assert_eq!(line(&m)["value"]["appId"], json!("org.example.a"));
        // Paused, it is still the last to have started.
        let pause = HashMap::from([("PlaybackStatus".to_string(), owned(Value::from("Paused".to_string())))]);
        m.apply(":1.a", PLAYER_INTERFACE, &pause, Instant::now());
        assert_eq!(line(&m)["value"]["appId"], json!("org.example.a"));
        m.name_lost(&format!("{PREFIX}.a"), ":1.a");
        assert_eq!(line(&m)["value"]["appId"], json!("org.example.b"));
        // A player that comes playing has just started.
        add(&mut m, "c", "Playing", true);
        assert_eq!(line(&m)["value"]["appId"], json!("org.example.c"));
    }

    #[test]
    fn a_player_not_read_makes_unknown_unless_one_plays() {
        let mut m = Model::default();
        add(&mut m, "a", "Paused", false);
        assert!(m.name_owned(&format!("{PREFIX}.slow"), ":1.slow"));
        assert_eq!(line(&m), json!({ "source": SOURCE, "state": "unknown" }));
        let play = HashMap::from([("PlaybackStatus".to_string(), owned(Value::from("Playing".to_string())))]);
        m.apply(":1.a", PLAYER_INTERFACE, &play, Instant::now());
        assert_eq!(line(&m)["value"]["appId"], json!("org.example.a"));
        assert!(matches!(m.apply(":1.slow", PLAYER_INTERFACE, &play, Instant::now()), Applied::ReadAgain));
    }

    #[test]
    fn past_the_cap() {
        let mut m = Model::default();
        for i in 0..MAX_PLAYERS {
            add(&mut m, &format!("p{i:02}"), "Stopped", false);
        }
        assert!(!m.name_owned(&format!("{PREFIX}.extra"), ":1.extra"));
        assert_eq!(line(&m)["state"], json!("unknown"));
        m.name_lost(&format!("{PREFIX}.extra"), ":1.extra");
        assert_eq!(line(&m)["state"], json!("value"));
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
        let seek = |rest: &str| parse_write(format!(r#"{{"write":"player.current","id":3,"value":{{"action":"seek","player":2{rest}}}}}"#).as_bytes());
        assert_eq!(seek(r#","track":7,"seconds":90.5"#).unwrap(), (3, Action::Seek { track: 7, us: 90_500_000 }, 2));
        assert_eq!(seek(r#","track":7,"seconds":1e300"#).unwrap().1, Action::Seek { track: 7, us: MAX_SPAN_US });
        for bad in ["", r#","track":7"#, r#","seconds":1"#, r#","track":7,"seconds":-1"#, r#","track":7,"seconds":"1""#, r#","track":7,"seconds":null"#] {
            assert!(matches!(seek(bad), Err((Some(3), _))), "{bad}");
        }
    }

    #[test]
    fn a_place_is_asked_for_in_a_track_with_an_id_and_an_end() {
        let minute = || Some(Value::from(60_000_000i64));
        let can = |props: &HashMap<String, OwnedValue>| {
            let mut m = Model::default();
            one(&mut m, props, Instant::now());
            line(&m)["value"]["canSeek"] == json!(true)
        };
        let says = |mut props: HashMap<String, OwnedValue>, key: &str, v: bool| {
            props.insert(key.to_string(), owned(Value::from(v)));
            props
        };
        assert!(can(&says(track("Playing", "x", minute(), None, None), "CanSeek", true)));
        assert!(!can(&track("Playing", "x", minute(), None, None)), "it does not say that it can");
        assert!(!can(&says(track("Playing", "x", None, None, None), "CanSeek", true)), "a stream");
        assert!(!can(&says(player("Playing", "x"), "CanSeek", true)), "no id and no end");
        assert!(!can(&says(says(track("Playing", "x", minute(), None, None), "CanSeek", true), "CanControl", false)));
    }

    #[test]
    fn a_track_id_that_can_be_given_back() {
        let id = |v: Value<'static>| track_id(&owned(v)).map(|id| id.to_string());
        let path = |p: &'static str| Value::from(zbus::zvariant::ObjectPath::try_from(p).unwrap());
        assert_eq!(id(path("/a/1")).as_deref(), Some("/a/1"));
        assert_eq!(id(Value::from("/a/1")).as_deref(), Some("/a/1"));
        for no in [path(NO_TRACK), Value::from("app:track:1"), Value::from(""), Value::from(7u32), Value::from(format!("/{}", "a".repeat(MAX_TRACK_ID)))] {
            assert_eq!(id(no.try_clone().unwrap()), None, "{no:?}");
        }
    }

    #[test]
    fn a_later_press_of_its_kind_takes_its_place() {
        let (a, b) = (Action::Seek { track: 1, us: 1 }, Action::Seek { track: 1, us: 2 });
        assert!(a.is_replaced_by(b) && Action::Play.is_replaced_by(Action::Pause));
        assert!(!a.is_replaced_by(Action::Pause) && !Action::Play.is_replaced_by(b) && !Action::Next.is_replaced_by(Action::Next));
        // Of a player, and a place of its song.
        let mut m = Model::default();
        add(&mut m, "a", "Playing", true);
        let (_, p) = m.shown().unwrap();
        assert!(Action::Next.is_for(p.id, p) && Action::Seek { track: p.song, us: 0 }.is_for(p.id, p));
        assert!(!Action::Next.is_for(p.id + 1, p) && !Action::Seek { track: p.song + 1, us: 0 }.is_for(p.id, p));
    }

    #[test]
    fn the_position_is_carried_to_the_line_and_stops_with_a_pause() {
        let t0 = Instant::now();
        let mut m = Model::default();
        one(&mut m, &track("Playing", "x", Some(Value::from(200_000_000i64)), Some(Value::from(30_000_000i64)), Some(Value::from(1.0f64))), t0);
        let later = t0 + Duration::from_millis(2500);
        let l = m.line(later).unwrap();
        assert_eq!(l.at(later)["value"]["length"], json!(200.0));
        assert_eq!(l.at(later)["value"]["position"], json!({ "seconds": 32.5, "rate": 1.0 }));
        // The same reading is the same line, whenever it is offered.
        assert_eq!(l.key(), m.line(later + Duration::from_secs(9)).unwrap().key());
        // A pause: where it was at the pause, and still; its position to be read.
        assert!(matches!(m.apply(":1.a", PLAYER_INTERFACE, &status("Paused"), later), Applied::Moved));
        let much_later = later + Duration::from_secs(60);
        assert_eq!(m.line(much_later).unwrap().at(much_later)["value"]["position"], json!({ "seconds": 32.5, "rate": 0.0 }));
        // Carried no further than the length.
        m.apply(":1.a", PLAYER_INTERFACE, &status("Playing"), later);
        let past = later + Duration::from_secs(1000);
        assert_eq!(m.line(past).unwrap().at(past)["value"]["position"]["seconds"], json!(200.0));
        // The same state again is no change.
        assert!(matches!(m.apply(":1.a", PLAYER_INTERFACE, &status("Playing"), past), Applied::Done));
    }

    #[test]
    fn a_rate_is_believed_from_a_tenth_to_ten() {
        let t0 = Instant::now();
        for (rate, taken) in [(Value::from(2.0f64), 2.0), (Value::from(0.0f64), 1.0), (Value::from(-1.0f64), 1.0), (Value::from(1e9f64), 1.0),
                              (Value::from(f64::NAN), 1.0), (Value::from(f64::INFINITY), 1.0), (Value::from(2i32), 1.0)] {
            let mut m = Model::default();
            one(&mut m, &track("Playing", "x", None, Some(Value::from(0i64)), Some(rate)), t0);
            assert_eq!(m.line(t0).unwrap().at(t0)["value"]["position"]["rate"], json!(taken));
        }
        // A change of rate is a change: the position is read again.
        let mut m = Model::default();
        one(&mut m, &track("Playing", "x", None, Some(Value::from(0i64)), None), t0);
        let faster = HashMap::from([("Rate".to_string(), owned(Value::from(2.0f64)))]);
        assert!(matches!(m.apply(":1.a", PLAYER_INTERFACE, &faster, t0 + Duration::from_secs(1)), Applied::Moved));
        let t2 = t0 + Duration::from_secs(2);
        assert_eq!(m.line(t2).unwrap().at(t2)["value"]["position"], json!({ "seconds": 3.0, "rate": 2.0 }));
    }

    #[test]
    fn a_length_or_position_not_believed_is_null() {
        let t0 = Instant::now();
        let week = MAX_SPAN_US;
        let lengths: [(Value<'static>, Json); 9] = [
            (Value::from(-1i64), Json::Null),
            (Value::from(0i64), Json::Null),
            (Value::from(week + 1), Json::Null),
            (Value::from(i64::MIN), Json::Null),
            (Value::from(u64::MAX), Json::Null),
            (Value::from("200000000"), Json::Null),
            (Value::from(f64::NAN), Json::Null),
            (Value::from(150_000_000.4f64), json!(150.0)),
            (Value::from(90_000_000u64), json!(90.0)),
        ];
        for (length, taken) in lengths {
            let mut m = Model::default();
            one(&mut m, &track("Paused", "x", Some(length), Some(Value::from(1_000_000i64)), None), t0);
            assert_eq!(line(&m)["value"]["length"], taken);
            assert_eq!(line(&m)["value"]["position"]["seconds"], json!(1.0));
        }
        // With a length of 100 s.
        let positions: [(Value<'static>, Json); 8] = [
            (Value::from(-1i64), Json::Null),
            (Value::from(i64::MIN), Json::Null),
            (Value::from(106_000_000i64), Json::Null),
            (Value::from(103_000_000i64), json!({ "seconds": 100.0, "rate": 0.0 })),
            (Value::from("5"), Json::Null),
            (Value::from(5.0f64), Json::Null),
            (Value::from(true), Json::Null),
            (Value::from(5_000_000i32), json!({ "seconds": 5.0, "rate": 0.0 })),
        ];
        for (position, taken) in positions {
            let mut m = Model::default();
            one(&mut m, &track("Paused", "x", Some(Value::from(100_000_000i64)), Some(position), None), t0);
            assert_eq!(line(&m)["value"]["position"], taken);
            assert_eq!(line(&m)["value"]["length"], json!(100.0));
        }
        // With no length (a stream), a position up to a week.
        let mut m = Model::default();
        one(&mut m, &track("Paused", "x", None, Some(Value::from(week + 1)), None), t0);
        assert_eq!(line(&m)["value"]["position"], Json::Null);
        let mut m = Model::default();
        one(&mut m, &track("Paused", "x", None, Some(Value::from(3_600_000_000i64)), None), t0);
        assert_eq!(line(&m)["value"]["position"], json!({ "seconds": 3600.0, "rate": 0.0 }));
    }

    #[test]
    fn a_new_track_waits_a_gap_for_its_position_and_never_shows_the_last() {
        let t0 = Instant::now();
        let mut m = Model::default();
        one(&mut m, &track("Playing", "x", Some(Value::from(200_000_000i64)), Some(Value::from(50_000_000i64)), None), t0);
        let next = track("Playing", "next one", Some(Value::from(100_000_000i64)), None, None);
        let t1 = t0 + Duration::from_secs(1);
        assert!(matches!(m.apply(":1.a", PLAYER_INTERFACE, &next, t1), Applied::Moved));
        assert_eq!(m.line(t1).unwrap_err(), t1 + LINE_GAP);
        // Past the gap: the line goes, with no position.
        let l = m.line(t1 + LINE_GAP).unwrap().at(t1 + LINE_GAP);
        assert_eq!((l["value"]["title"].clone(), l["value"]["length"].clone(), l["value"]["position"].clone()), (json!("next one"), json!(100.0), Json::Null));
        // Another change meanwhile does not hold it longer.
        let again = track("Playing", "and again", Some(Value::from(100_000_000i64)), None, None);
        m.apply(":1.a", PLAYER_INTERFACE, &again, t1 + LINE_GAP);
        assert!(m.line(t1 + LINE_GAP).is_ok());
        // A read sent before a change is dropped; one sent after is taken.
        let count = m.position_count(":1.a").unwrap();
        m.position_read(":1.a", count - 1, Some((owned(Value::from(70_000_000i64)), t1)));
        assert_eq!(m.line(t1 + LINE_GAP).unwrap().at(t1)["value"]["position"], Json::Null);
        m.position_read(":1.a", count, Some((owned(Value::from(2_000_000i64)), t1)));
        assert_eq!(m.line(t1).unwrap().at(t1)["value"]["position"], json!({ "seconds": 2.0, "rate": 1.0 }));
        // A player that does not answer for it: null.
        m.apply(":1.a", PLAYER_INTERFACE, &next, t1);
        let count = m.position_count(":1.a").unwrap();
        m.position_read(":1.a", count, None);
        assert_eq!(m.line(t1).unwrap().at(t1)["value"]["position"], Json::Null);
    }

    #[test]
    fn a_seek_is_believed_as_a_read_is_and_drops_a_read_in_flight() {
        let t0 = Instant::now();
        let mut m = Model::default();
        one(&mut m, &track("Paused", "x", Some(Value::from(100_000_000i64)), Some(Value::from(0i64)), None), t0);
        let count = m.position_count(":1.a").unwrap();
        assert!(matches!(m.seeked(":1.a", 40_000_000, t0), Applied::Done));
        m.position_read(":1.a", count, Some((owned(Value::from(1i64)), t0)));
        assert_eq!(line(&m)["value"]["position"]["seconds"], json!(40.0));
        m.seeked(":1.a", 102_000_000, t0);
        assert_eq!(line(&m)["value"]["position"]["seconds"], json!(100.0));
        m.seeked(":1.a", 200_000_000, t0);
        assert_eq!(line(&m)["value"]["position"], Json::Null);
        m.seeked(":1.a", -5, t0);
        assert_eq!(line(&m)["value"]["position"], Json::Null);
        // A seek of another player than the one shown is no change of the line.
        add(&mut m, "b", "Stopped", false);
        m.seeked(":1.a", 10_000_000, t0);
        let before = m.line(t0).unwrap().key();
        m.seeked(":1.b", 10_000_000, t0);
        assert_eq!(m.line(t0).unwrap().key(), before);
        assert!(matches!(m.seeked(":1.nobody", 1, t0), Applied::Ignored));
    }
}
