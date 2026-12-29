//! The player family: the source `player.current`, the media player the bar shows, read from the
//! players that announce themselves on the session bus by the media player interface (MPRIS).
//!
//! What the app is told, one line each time it changes:
//! - `noService`: no session bus that answers;
//! - `unknown`: a player is there that the helper cannot read (past the cap of players kept, or
//!   one that did not answer), and none of those it has read is playing; or the bus lets nobody
//!   follow it;
//! - a value: `isPresent` (false with no player), then the player's `player` (a small number the
//!   helper counts, never a bus name), its `appId`, `title`, `artist` and `state`, and what it says
//!   it can do (`canPlay`, `canPause`, `canGoNext`, `canGoPrevious`, `canSeek`); the track's `length`
//!   in seconds, and its `position`, `{seconds, rate}`: where the track is as the line is written,
//!   and how fast it moves from there (0 when it does not), so that the app advances it itself.
//!
//! The app is the one behind the player, found from its process (kit_artwork::process), and null
//! where that is not certain: a program that is neither a sandboxed app nor one of the image's in
//! its own unit. The names a player gives itself, on the bus and in its `Identity`, are no app's
//! (D408): any program can take them, and neither is passed on.
//!
//! What is known of a player is its last answer, whole, its position included. What it says of a
//! change, or of a seek, only has it read again (reads.rs says when): so there is one state a player,
//! never one put together of what it said and what it answered, in an order nobody can be sure of. A
//! length or position that is negative, not a number, past a week, or a position more than 5 s past
//! the length, is not believed: null. A rate outside 0.1 to 10 is taken as 1.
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
//! just gone on to another passes it over. `{"action":"pauseAll"}` (T2489) names none: every player that
//! plays is paused, whichever is shown, each once and side by side, and the writes that wait are
//! superseded, so that no play pressed before it starts one after it.
//!
//! The helper sleeps until the bus, the app or a call's end says something, or until the next line
//! may be written or the next read begin. It uses the clock to ask again in two cases only: while
//! there is no bus, or none that answers (bus.rs); and while a player is muted, which is read twice a
//! second until it is followed again (reads.rs). With every player followed, nothing is polled.
//!
//! Any program of the person can speak on the bus, so nothing that it says waits in a number it
//! chooses. Here the signals are looked at as they come and leave at most a mark, and a full queue
//! holds the bus back and loses none. What is on its way stays small because only the players kept are
//! followed, each by a rule of its own, and one that says too much has its rule taken away.
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::ops::RangeInclusive;
use std::sync::Arc;
use std::time::Duration;

use futures_lite::{StreamExt, future, stream};
use kit_artwork::MAX_BODY;
use kit_artwork::process::Process;
use kit_artwork::says::{PROPERTIES as TAKEN, Properties, Texts};
use kit_artwork::song::{Digest, song};
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::{Receiver, Sender, channel};
use tokio::sync::oneshot;
use tokio::task::JoinSet;
use tokio::time::Instant;
use zbus::message::{Flags, Type as MessageType};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MatchRule, Message, MessageStream};

use crate::Outside;
use crate::artwork::{self, Address, Asker, Song, Step};
use crate::bus::{self, Failure, Tries};
use crate::lines;
use crate::reads::{Reads, Said};

const SOURCE: &str = "player.current";
const PREFIX: &str = "org.mpris.MediaPlayer2";
const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER_INTERFACE: &str = "org.mpris.MediaPlayer2.Player";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
/// The bus itself: who owns which name. Its list of players is read in turn with the players.
pub(crate) const BUS: &str = "org.freedesktop.DBus";

/// How long a player has to answer a read or a call.
const CALL_LIMIT: Duration = Duration::from_secs(2);
/// The most players kept; past it a newcomer is not read (a desktop has a few; any program on the
/// bus can announce many).
const MAX_PLAYERS: usize = 32;
/// The most names whose owner is asked for in the bus's list, and the most kept of one player.
const MAX_NAMES: usize = 256;
const MAX_NAMES_EACH: usize = 16;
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
/// The most that waits for the loop of each: the app's lines, and what the calls' ends bring.
const MAX_WAITING: usize = 16;

/// A player's picture may come in a signal as well as in an answer. So few wait that all of them
/// together hold 64 MB at most.
const LIMITS: rouge_bus::Limits = bus::limits(MAX_BODY, MAX_BODY, 7);

/// All that the bus sends, until it ends.
type Signals = stream::Boxed<zbus::Result<Message>>;

enum Event {
    /// A line of the app's.
    Input(Vec<u8>),
    /// A signal of the bus, one of those subscribed to.
    Signal(Message),
    /// The bus's list of players was read.
    Listed(Result<Listed, Failure>),
    /// A player was read; or not, and what is known of it then.
    Read(Who, Result<Answer, Known>),
    /// A write's call ended.
    Called(u64, Json),
    /// The calls of a pause of all ended.
    PausedAll(u64, Json),
    /// The run for a picture ended.
    Artwork(artwork::Answer),
    BusEnded,
}

/// A player as a read names it: one that left and came back on its connection is another.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Who {
    /// Its unique name on the bus.
    owner: String,
    /// Its number.
    id: u64,
}

/// A player's answer to a read.
struct Answer {
    /// The app behind it.
    app: Option<String>,
    /// What its own interface says, of what is asked for. What is left out is not there.
    says: HashMap<String, OwnedValue>,
    /// When it answered.
    at: Instant,
}

/// The names of the namespace and their owners, and whether there are more than were asked for.
struct Listed {
    players: Vec<(String, String)>,
    is_more: bool,
}

/// Writes the source's state, and again at each change, until the bus goes. The input's end ends
/// the process from the input's own thread, whatever this one waits for.
pub async fn run(outside: Outside) {
    let outside = Arc::new(outside);
    let (tx, mut input) = channel(MAX_WAITING);
    crate::input::spawn(move |line| tx.blocking_send(line).is_ok(), || std::process::exit(0));

    let mut tries = Tries::new("player");
    let mut before = BeforeBus::default();
    loop {
        let failure = match before.during(connect(), &mut input).await {
            Ok((conn, signals)) => match follow(&conn, signals, &mut input, &outside, &mut before).await {
                Some(failure) => failure,
                // The process ends, and the package starts another (packages/system/src/family.ts): the
                // players' numbers are of this one's bus.
                None => return,
            },
            Err(failure) => failure,
        };
        before.failed(failure.state);
        before.during(tokio::time::sleep(tries.failed(failure)), &mut input).await;
    }
}

/// Follows the players on a bus until it ends; or until it fails to list them at the start, or ends
/// before it has, with nothing said yet.
async fn follow(
    conn: &Connection,
    mut signals: Signals,
    input: &mut Receiver<Vec<u8>>,
    outside: &Arc<Outside>,
    before: &mut BeforeBus,
) -> Option<Failure> {
    // What the calls' ends bring.
    let (tx, mut ends) = channel(MAX_WAITING);
    let mut model = Model::default();
    let mut reads = Reads::default();
    reads.want(BUS, Instant::now());
    // While the list is being read: the names that changed owner meanwhile, whose signals are as new.
    let mut changed_since: Option<HashSet<String>> = None;
    // The players there at the start, once listed: the first line waits until each has answered once,
    // or its bound has ended.
    let mut starting: Option<HashSet<String>> = None;
    let mut out = Throttle::default();
    let mut writes = Writes::default();
    // The artwork: its rules, the way to end the run there is, and the last line's song and picture.
    let mut asker = Asker::default();
    let mut cancel: Option<oneshot::Sender<()>> = None;
    let mut last_artwork = None;

    loop {
        let is_starting = starting.as_ref().is_none_or(|left| !left.is_empty());
        let now = Instant::now();
        if !is_starting {
            out.offer(model.line(), now);
            // A change of player supersedes the writes pressed on the one before.
            if writes.shown != model.shown_id() {
                writes.shown = model.shown_id();
                writes.supersede_waiting();
            }
            writes.start_next(conn, &tx, &model);
        }
        let song = model.song();
        asker.want(song.clone().filter(|_| before.is_artwork_watched && !is_starting), now);
        let ask_at = loop {
            match asker.next(now) {
                Step::Start(key) => {
                    let (end, ended) = oneshot::channel();
                    cancel = Some(end);
                    let tx = tx.clone();
                    tokio::spawn(async move {
                        let _ = tx.send(Event::Artwork(artwork::run(key, ended).await)).await;
                    });
                }
                Step::Cancel => drop(cancel.take()),
                Step::Read(owner) => reads.want(&owner, now),
                Step::Wait(until) => break until,
            }
        };

        // Until something changes what is known. What a player says does not: it has it read.
        let event = loop {
            // Looked at each time round, so that no number of events puts them off.
            let now = Instant::now();
            for (owner, is_to_follow) in reads.begin(now) {
                if owner == BUS {
                    changed_since = Some(HashSet::new());
                    spawn_list(conn, &tx);
                } else if let Some(who) = model.who(&owner) {
                    if is_to_follow {
                        send_rule(conn, "AddMatch", &owner).await;
                    }
                    spawn_read(conn, &tx, outside, who);
                } else {
                    reads.ended(&owner);
                    reads.forget(&owner);
                }
            }
            if out.due.is_some_and(|due| due <= now) {
                out.flush(now);
            }
            // Its line comes after the song's own, never before.
            if before.is_artwork_watched && !is_starting && out.due.is_none() && last_artwork != Some(asker.shown()) {
                last_artwork = Some(asker.shown());
                lines::send(&asker.line());
            }
            if ask_at.is_some_and(|at| at <= now) {
                break None;
            }
            let until = out.due.into_iter().chain(ask_at).chain(reads.next()).min();
            match next(input, &mut ends, &mut signals, until).await {
                Some(Event::Signal(signal)) => {
                    let header = signal.header();
                    // Who sent it, first: nothing of a muted player is read.
                    match header.sender().map(|sender| (sender.as_str(), reads.said(sender.as_str(), Instant::now()))) {
                        Some((_, Said::PassOver)) => {}
                        Some((sender, Said::Mute)) => send_rule(conn, "RemoveMatch", sender).await,
                        _ => match model.heard(&signal) {
                            Heard::Nothing => {}
                            Heard::Change(owner) => reads.want(&owner, Instant::now()),
                            Heard::Owner { name, old, new } => {
                                let now = Instant::now();
                                if model.name_lost(&name, &old) {
                                    if reads.forget(&old) {
                                        send_rule(conn, "RemoveMatch", &old).await;
                                    }
                                    if let Some(left) = &mut starting {
                                        left.remove(&old);
                                    }
                                }
                                // What was past the cap may have its place now.
                                if !old.is_empty() && model.is_over {
                                    reads.want(BUS, now);
                                }
                                if model.name_owned(&name, &new, false) {
                                    reads.want(&new, now);
                                }
                                if let Some(names) = &mut changed_since {
                                    names.insert(name);
                                }
                                break None;
                            }
                        },
                    }
                }
                Some(event) => break Some(event),
                None => {}
            }
        };
        // Whether this is the answer of the read for the artwork, and if so whether there is one.
        let mut was_read = None;
        match event {
            None | Some(Event::Signal(_)) => {}
            // It may end before its list fails for that.
            Some(Event::BusEnded) => {
                writes.give_up_all();
                return starting.is_none().then(bus::ended);
            }
            Some(Event::Listed(listed)) => {
                reads.ended(BUS);
                let changed = changed_since.take().unwrap_or_default();
                match listed {
                    Ok(Listed { players, is_more }) => {
                        let now = Instant::now();
                        // One refused meanwhile is on no list: it is read again.
                        let is_one_missed = model.is_over && !changed.is_empty();
                        model.is_over = is_more || is_one_missed;
                        if is_one_missed {
                            reads.want(BUS, now);
                        }
                        // A start said before its player is kept, here, is not counted: of those that play
                        // already the first by name is shown, until the next one starts.
                        let mut new = HashSet::new();
                        for (name, owner) in players {
                            if !changed.contains(&name) && model.name_owned(&name, &owner, true) {
                                reads.want(&owner, now);
                                new.insert(owner);
                            }
                        }
                        starting.get_or_insert(new);
                    }
                    Err(failure) if starting.is_none() => {
                        writes.give_up_all();
                        return Some(failure);
                    }
                    // Those kept stay, and it is read again, by the rules of any read.
                    Err(_) => reads.want(BUS, Instant::now()),
                }
            }
            Some(Event::Read(who, answer)) => {
                reads.ended(&who.owner);
                // Not of a player that has gone, nor taken for another on its connection since.
                if model.is_kept(&who) {
                    if let Some(left) = &mut starting {
                        left.remove(&who.owner);
                    }
                    // The last one asked for: it began after all that the player has said.
                    let is_last = !reads.is_wanted(&who.owner);
                    was_read = (is_last && asker.is_reading(&who.owner)).then_some(answer.is_ok());
                    match answer {
                        Ok(answer) => model.read(&who.owner, answer, is_last),
                        Err(known) => {
                            if known == Known::TooLarge && reads.forget(&who.owner) {
                                send_rule(conn, "RemoveMatch", &who.owner).await;
                            }
                            model.not_read(&who.owner, known);
                        }
                    }
                }
            }
            // A player says where it is once it has gone to a place, or says nothing: it is read again.
            Some(Event::Called(id, result)) => {
                if let Some(who) = writes.called(id, result).filter(|who| model.is_kept(who)) {
                    reads.want(&who.owner, Instant::now());
                }
            }
            Some(Event::PausedAll(id, result)) => lines::send(&answer(Some(id), result)),
            Some(Event::Artwork(answer)) => asker.ended(answer, Instant::now()),
            Some(Event::Input(line)) => match artwork::is_watched(&line) {
                Some(is_watched) => {
                    before.watch_artwork(is_watched);
                    last_artwork = None;
                }
                None => writes.take(&line, &model),
            },
        }
        match was_read {
            Some(is_answered) => asker.was_read(is_answered, Instant::now()),
            None if model.song() != song => asker.said_another(),
            None => {}
        }
    }
}

/// The next event, or none by `until`. The app's lines and the calls' ends first: there are few, and
/// the signals are any program's to send.
async fn next(input: &mut Receiver<Vec<u8>>, ends: &mut Receiver<Event>, signals: &mut Signals, until: Option<Instant>) -> Option<Event> {
    let line = async {
        match input.recv().await {
            Some(line) => Event::Input(line),
            None => future::pending().await,
        }
    };
    let end = async {
        match ends.recv().await {
            Some(event) => event,
            None => future::pending().await,
        }
    };
    let signal = async {
        loop {
            match signals.next().await {
                // The answers to the calls come this way too, and are the calls' own to take.
                Some(Ok(message)) if message.message_type() == MessageType::Signal => break Event::Signal(message),
                Some(_) => {}
                None => break Event::BusEnded,
            }
        }
    };
    let event = future::or(future::or(line, end), signal);
    match until {
        Some(until) => tokio::time::timeout_at(until, event).await.ok(),
        None => Some(event.await),
    }
}

/// Before there is a bus: what the app has been told, and whether it watches the artwork.
#[derive(Default)]
struct BeforeBus {
    state: Option<&'static str>,
    is_artwork_watched: bool,
    /// The watch there is has had its answer.
    is_artwork_told: bool,
}

impl BeforeBus {
    /// Does `work`, and answers the app meanwhile: with no player to be known, a watch of the
    /// artwork is told that there is no service, and each write is unavailable.
    async fn during<T>(&mut self, work: impl Future<Output = T>, input: &mut Receiver<Vec<u8>>) -> T {
        let mut work = std::pin::pin!(work);
        loop {
            let done = async { Err(work.as_mut().await) };
            let line = match future::or(done, async { Ok(input.recv().await) }).await {
                Err(done) => return done,
                Ok(Some(line)) => line,
                // The input has ended, and the process with it.
                Ok(None) => return work.await,
            };
            match artwork::is_watched(&line) {
                Some(is_watched) => {
                    self.watch_artwork(is_watched);
                    self.say_no_artwork();
                }
                None => {
                    let id = serde_json::from_slice::<Json>(&line).ok().and_then(|o| o["id"].as_u64());
                    lines::send(&answer(id, json!({ "result": "unavailable" })));
                }
            }
        }
    }

    /// A try failed: said when it is news.
    fn failed(&mut self, state: &'static str) {
        if self.state.replace(state) != Some(state) {
            lines::send(&json!({ "source": SOURCE, "state": state }));
        }
        self.say_no_artwork();
    }

    fn watch_artwork(&mut self, is_watched: bool) {
        (self.is_artwork_watched, self.is_artwork_told) = (is_watched, false);
    }

    /// Once a watch, and not before the source itself has said anything.
    fn say_no_artwork(&mut self) {
        if self.is_artwork_watched && !self.is_artwork_told && self.state.is_some() {
            self.is_artwork_told = true;
            lines::send(&json!({ "source": artwork::SOURCE, "state": "noService" }));
        }
    }
}

/// One try: the session bus, and the signals that are followed on it.
async fn connect() -> Result<(Connection, Signals), Failure> {
    let conn = bus::session(LIMITS).await?;
    let signals = bus::step("subscribe", subscribe(&conn)).await?;
    Ok((conn, signals))
}

/// The one stream of all that the bus sends, with the rule for the names of the namespace changing
/// owner. Each followed player's changes and seeks come on it too, by a rule of its own (send_rule):
/// the bus filters them, so that its other traffic never wakes the helper.
async fn subscribe(conn: &Connection) -> zbus::Result<Signals> {
    // Listening before the rule is asked for: what it brings from then on is all here.
    let signals = MessageStream::from(conn).boxed();
    let owners = MatchRule::builder().msg_type(MessageType::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?.arg0ns(PREFIX)?.build();
    conn.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "AddMatch", &(owners.to_string(),)).await?;
    Ok(signals)
}

/// `AddMatch` or `RemoveMatch` of the rule that follows a player. Sent, and no answer waited for: the
/// bus takes what a connection sends in order, so the rule is there before the bus passes on the read
/// sent after it, and is never taken away before it was added.
async fn send_rule(conn: &Connection, method: &str, owner: &str) {
    let sent = async {
        let rule = MatchRule::builder().msg_type(MessageType::Signal).sender(owner)?.path(PATH)?.build().to_string();
        let message = Message::method_call("/org/freedesktop/DBus", method)?.destination(BUS)?.interface(BUS)?.with_flags(Flags::NoReplyExpected)?;
        conn.send(&message.build(&(rule,))?).await
    };
    // It fails only with the bus gone, which ends the stream.
    let _: zbus::Result<()> = sent.await;
}

/// Reads the bus's list of players, in a task of its own with its bound.
fn spawn_list(conn: &Connection, tx: &Sender<Event>) {
    let (conn, tx) = (conn.clone(), tx.clone());
    tokio::spawn(async move {
        let _ = tx.send(Event::Listed(bus::step("list the players", players_now(&conn)).await)).await;
    });
}

/// The names of the namespace now, with their owners, until there are more of either than are kept.
async fn players_now(conn: &Connection) -> zbus::Result<Listed> {
    let names: Vec<String> = conn.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "ListNames", &()).await?.body().deserialize()?;
    let mut names = names.into_iter().filter(|name| is_player_name(name));
    let mut players = Vec::new();
    let mut owners = HashSet::new();
    let mut asked = 0;
    loop {
        // The owners are asked for together, as many at once as there are players kept: each answer
        // waits behind the signals there are for the helper, so that one after another, on a busy bus
        // and a slow computer, many names take longer than the step is given.
        let mut asks = JoinSet::new();
        let mut answers = Vec::new();
        for (i, name) in names.by_ref().take(MAX_PLAYERS.min(MAX_NAMES - asked)).enumerate() {
            let conn = conn.clone();
            asks.spawn(async move { (i, owner_of(&conn, &name).await, name) });
            answers.push(None);
        }
        if answers.is_empty() {
            break;
        }
        asked += answers.len();
        while let Some(done) = asks.join_next().await {
            let (i, owner, name) = done.expect("a call for a name's owner");
            answers[i] = Some((owner?, name));
        }
        // In the list's order, which gives the players their numbers.
        for (owner, name) in answers.into_iter().flatten() {
            let Some(owner) = owner else { continue };
            owners.insert(owner.clone());
            players.push((name, owner));
        }
        if owners.len() > MAX_PLAYERS {
            break;
        }
    }
    Ok(Listed { players, is_more: names.next().is_some() })
}

/// Who owns a name of the bus; nobody for one that went since it was listed.
async fn owner_of(conn: &Connection, name: &str) -> zbus::Result<Option<String>> {
    match conn.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetNameOwner", &(name,)).await {
        Ok(reply) => Ok(Some(reply.body().deserialize()?)),
        Err(zbus::Error::MethodError(error, ..)) if error.as_str() == "org.freedesktop.DBus.Error.NameHasNoOwner" => Ok(None),
        Err(e) => Err(e),
    }
}

fn is_player_name(name: &str) -> bool {
    name.strip_prefix(PREFIX).is_some_and(|rest| rest.starts_with('.') && rest.len() > 1)
}

/// Reads a player whole, in a task of its own with its bound, so that a player that never answers
/// holds up nobody.
fn spawn_read(conn: &Connection, tx: &Sender<Event>, outside: &Arc<Outside>, who: Who) {
    let (conn, tx, outside) = (conn.clone(), tx.clone(), Arc::clone(outside));
    tokio::spawn(async move {
        let read = tokio::time::timeout(CALL_LIMIT, async {
            let reply = conn.call_method(Some(who.owner.as_str()), PATH, Some(PROPERTIES), "GetAll", &(PLAYER_INTERFACE,)).await?;
            // The position in it is as of its answer.
            let at = Instant::now();
            let body = reply.body();
            zbus::Result::Ok(if kit_artwork::is_too_large(&body) || rouge_bus::is_cut(&reply) { None } else { Some((body.deserialize::<Properties>()?.0, at)) })
        })
        .await;
        let answer = match read {
            Ok(Ok(Some((says, at)))) => Ok(Answer { app: app_behind(&conn, &who.owner, &outside).await, says, at }),
            Ok(Ok(None)) => {
                eprintln!("kit-system: player: a player answered with more than {MAX_BODY} bytes; left out until it goes");
                Err(Known::TooLarge)
            }
            Ok(Err(e)) => {
                eprintln!("kit-system: player: cannot read a player: {}", words_of(&e));
                Err(Known::No)
            }
            Err(_) => {
                eprintln!("kit-system: player: a player did not answer in {} s; left out until it changes", CALL_LIMIT.as_secs());
                Err(Known::No)
            }
        };
        let _ = tx.send(Event::Read(who, answer)).await;
    });
}

/// The app behind a player, asked of the bus and not of the player, with a bound of its own: one whose
/// app is not known is still a player, and its answer counts.
async fn app_behind(conn: &Connection, owner: &str, outside: &Outside) -> Option<String> {
    let process = tokio::time::timeout(CALL_LIMIT, Process::behind(conn, owner)).await.ok()?.ok()?;
    process.app(outside.group_of, &outside.units)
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
    /// is the same line. Where nothing moves, the moment it was read tells nothing.
    fn key(&self) -> String {
        let position = self.position.map(|c| (c.us, c.rate, c.most, (c.rate != 0.0).then_some(c.at)));
        format!("{}{position:?}", self.json)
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

/// What a write asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asked {
    /// A press on the player of this number.
    Press(Action, u64),
    /// Every player that plays is to pause.
    PauseAll,
}

/// The call under way, and for a place in a track, whose.
struct Running {
    id: u64,
    seek: Option<Who>,
}

/// The writes: one call at a time, the others waiting in order.
#[derive(Default)]
struct Writes {
    /// The player shown when the waiting writes were pressed.
    shown: Option<u64>,
    running: Option<Running>,
    waiting: VecDeque<(u64, Action, u64)>,
    /// The pauses of all that wait until the players are known.
    all: Vec<u64>,
}

impl Writes {
    /// A write from the app: checked, then waiting. A waiting one is replaced by a later one of its
    /// kind; skips count, up to MAX_SKIPS waiting.
    fn take(&mut self, line: &[u8], model: &Model) {
        let (id, action, player) = match parse_write(line) {
            Ok((id, Asked::Press(action, player))) => (id, action, player),
            Ok((id, Asked::PauseAll)) => {
                self.supersede_waiting();
                return self.all.push(id);
            }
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

    /// The bus went before the players were known: the pauses of all that wait reach nobody.
    fn give_up_all(&mut self) {
        for id in self.all.drain(..) {
            lines::send(&answer(Some(id), json!({ "result": "unavailable" })));
        }
    }

    /// Starts the next waiting write, if none is running. One the player says it cannot do is
    /// refused at once: the interface says such a call does nothing, so "done" would be untrue.
    fn start_next(&mut self, conn: &Connection, tx: &Sender<Event>, model: &Model) {
        for id in self.all.drain(..) {
            spawn_pause_all(conn, tx, id, model.to_pause());
        }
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
            self.running = Some(Running { id, seek: place.is_some().then(|| who.clone()) });
            let conn = conn.clone();
            let tx = tx.clone();
            tokio::spawn(async move {
                let result = call(&conn, &who.owner, action, place).await;
                let _ = tx.send(Event::Called(id, result)).await;
            });
        }
    }

    /// A call ended: its answer to the app. For a place in a track that the player took, whose.
    fn called(&mut self, id: u64, result: Json) -> Option<Who> {
        let running = self.running.take_if(|r| r.id == id)?;
        let is_done = result["result"] == "done";
        lines::send(&answer(Some(id), result));
        running.seek.filter(|_| is_done)
    }
}

/// Asks a player for this; `place`: its track's id, and where in it, for that. How it ended, for the app.
async fn call(conn: &Connection, owner: &str, action: Action, place: Option<(OwnedObjectPath, i64)>) -> Json {
    let (to, interface) = (Some(owner), Some(PLAYER_INTERFACE));
    let call = async {
        match &place {
            Some((track, us)) => conn.call_method(to, PATH, interface, action.method(), &(track, us)).await,
            None => conn.call_method(to, PATH, interface, action.method(), &()).await,
        }
    };
    match tokio::time::timeout(CALL_LIMIT, call).await {
        Ok(Ok(_)) => json!({ "result": "done" }),
        Ok(Err(zbus::Error::MethodError(name, words, _))) if !is_gone(name.as_str()) => {
            let words = words.as_deref().and_then(|w| clean(w, MAX_DETAIL)).unwrap_or_else(|| name.to_string());
            json!({ "result": "refused", "detail": words })
        }
        Ok(Err(e)) => {
            eprintln!("kit-system: player: a call to the player failed: {}", words_of(&e));
            // The bus says when nobody had the name, so the call went nowhere; any
            // other failure may come after the player took it.
            let is_unsent = matches!(&e, zbus::Error::MethodError(name, _, _)
                if matches!(name.as_str(), "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner"));
            json!({ "result": if is_unsent { "unavailable" } else { "unknown" } })
        }
        Err(_) => {
            let detail = format!("the player did not answer in {} s", CALL_LIMIT.as_secs());
            eprintln!("kit-system: player: {detail}");
            json!({ "result": "unknown", "detail": detail })
        }
    }
}

/// Pauses these players side by side, each with its own time to answer, so that one that does not
/// holds up no other. The app has its answer once the last has ended; one that has gone plays nothing.
fn spawn_pause_all(conn: &Connection, tx: &Sender<Event>, id: u64, owners: Vec<String>) {
    let (conn, tx) = (conn.clone(), tx.clone());
    tokio::spawn(async move {
        let of = owners.len();
        let mut calls = JoinSet::new();
        for owner in owners {
            let conn = conn.clone();
            calls.spawn(async move { call(&conn, &owner, Action::Pause, None).await });
        }
        let mut paused = 0;
        while let Some(ended) = calls.join_next().await {
            paused += usize::from(ended.is_ok_and(|result| matches!(result["result"].as_str(), Some("done" | "unavailable"))));
        }
        let result = if paused == of {
            json!({ "result": "done" })
        } else {
            json!({ "result": "unknown", "detail": format!("{} of {of} players did not say that they paused", of - paused) })
        };
        let _ = tx.send(Event::PausedAll(id, result)).await;
    });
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

/// A write line: its id and what it asks for; or the answer to send.
fn parse_write(line: &[u8]) -> Result<(u64, Asked), (Option<u64>, Json)> {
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
        Some("pauseAll") => return Ok((id, Asked::PauseAll)),
        Some("next") => Action::Next,
        Some("previous") => Action::Previous,
        Some("seek") => {
            let track = o["value"]["track"].as_u64().ok_or_else(|| invalid("a place names the song it was pressed on"))?;
            let seconds = o["value"]["seconds"].as_f64().filter(|s| *s >= 0.0).ok_or_else(|| invalid("a place is 0 seconds or more"))?;
            Action::Seek { track, us: ((seconds * 1e6).round() as i64).min(MAX_SPAN_US) }
        }
        _ => return Err(invalid("the action is play, pause, next, previous, seek or pauseAll")),
    };
    let player = o["value"]["player"].as_u64().ok_or_else(|| invalid("a write names the player it was pressed on"))?;
    Ok((id, Asked::Press(action, player)))
}

/// Text from a player, to be drawn by another app: control characters (C0, C1, the line and
/// paragraph separators) become a space, the bidirectional controls go, the ends are trimmed and
/// the rest is cut to `max` characters. Nothing left is `None`. No more of it is looked at than that
/// takes.
pub fn clean(text: &str, max: usize) -> Option<String> {
    let kept = text.chars().filter_map(|c| match c {
        '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}' | '\u{2028}' | '\u{2029}' => Some(' '),
        '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => None,
        c => Some(c),
    });
    let cut: String = kept.skip_while(|c| c.is_whitespace()).take(max).collect();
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

impl Status {
    fn of(text: &str) -> Status {
        match text {
            "Playing" => Status::Playing,
            "Paused" => Status::Paused,
            "Stopped" => Status::Stopped,
            _ => Status::Unknown,
        }
    }
}

/// Whether a player has answered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Known {
    /// Its first read has not ended. It is not shown yet, and hides nothing.
    #[default]
    NotYet,
    Yes,
    /// Its last read had no answer: what it said before may be true no more.
    No,
    /// It answered with more than any player says, which was not opened. It is as if it were not
    /// there, and is not read again, until it goes.
    TooLarge,
}

/// What the source reads of a player, and nothing else: its last answer.
#[derive(Debug, Default)]
struct Player {
    /// The number the app is given for it.
    id: u64,
    /// Its names in the namespace (one, nearly always).
    names: BTreeSet<String>,
    /// It has had more names than are kept.
    is_cut: bool,
    known: Known,
    /// It was there before the helper looked, and has not answered: if it plays, nobody knows since when.
    is_found: bool,
    /// The id of the app behind it, where that is certain.
    app: Option<String>,
    title: Option<String>,
    artist: Option<String>,
    status: Status,
    /// Play, pause, next, previous, seek.
    can: [bool; 5],
    /// When it was last seen to start playing (a count, larger is later).
    started: Option<u64>,
    /// What it last said its state is, or answered if it has said nothing since.
    said: Status,
    /// It said that it started to play, and no answer has shown it yet: the same count, taken as it
    /// said so, since two that start together can answer in the other order.
    heard: Option<u64>,
    /// The number the app is given for its song, and what the song is (kit_artwork::song), once it
    /// is read.
    song: u64,
    song_identity: Option<Digest>,
    /// The player's own id of its track, which a call for a place in it gives back.
    track_id: Option<OwnedObjectPath>,
    artwork: Option<Address>,
    /// Microseconds, as believed.
    length: Option<i64>,
    /// As believed: 1 for any other.
    rate: f64,
    /// Microseconds, as believed, at that moment.
    position: Option<(i64, Instant)>,
}

/// What a signal of the bus is to the helper.
#[derive(Debug, PartialEq)]
enum Heard {
    Nothing,
    /// The player of this unique name says something else than it answered.
    Change(String),
    /// A name of the namespace has another owner; empty for none.
    Owner { name: String, old: String, new: String },
}

#[derive(Default)]
struct Model {
    /// The players kept, by their unique name on the bus.
    players: HashMap<String, Player>,
    /// There are players not kept, or may be: past the cap, or by a name that was not.
    is_over: bool,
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
    /// A name now owned by `owner`, if it is one of the namespace and has an owner. `is_found`: by the
    /// bus's list, and not seen to come. True when that is a player new to the model, to be read.
    fn name_owned(&mut self, name: &str, owner: &str, is_found: bool) -> bool {
        if !is_player_name(name) || owner.is_empty() {
            return false;
        }
        if let Some(p) = self.players.get_mut(owner) {
            if p.names.len() < MAX_NAMES_EACH {
                p.names.insert(name.to_string());
            } else {
                p.is_cut |= !p.names.contains(name);
            }
            return false;
        }
        if self.players.len() >= MAX_PLAYERS {
            if !self.is_over {
                eprintln!("kit-system: player: more than {MAX_PLAYERS} players; those past it are not read");
            }
            self.is_over = true;
            return false;
        }
        self.next_id += 1;
        self.players.insert(owner.to_string(), Player { id: self.next_id, names: BTreeSet::from([name.to_string()]), is_found, rate: 1.0, ..Player::default() });
        true
    }

    /// True when it was the last name of a player kept, which is one no more. With a name that was not
    /// kept it may still be one, as those past the cap are.
    fn name_lost(&mut self, name: &str, owner: &str) -> bool {
        let is_gone = self.players.get_mut(owner).is_some_and(|p| p.names.remove(name) && p.names.is_empty());
        if is_gone {
            self.is_over |= self.players.remove(owner).is_some_and(|p| p.is_cut);
        }
        is_gone
    }

    /// What a signal is, of those subscribed to, by who sent it. Only a kept player's is opened.
    fn heard(&mut self, signal: &Message) -> Heard {
        let header = signal.header();
        let (Some(sender), Some(interface), Some(member)) = (header.sender(), header.interface(), header.member()) else { return Heard::Nothing };
        if (interface.as_str(), member.as_str()) == (BUS, "NameOwnerChanged") {
            let body = signal.body();
            return match body.deserialize::<(String, String, String)>() {
                Ok((name, old, new)) if sender.as_str() == BUS && is_player_name(&name) => Heard::Owner { name, old, new },
                _ => Heard::Nothing,
            };
        }
        let is_players = matches!((interface.as_str(), member.as_str()), (PROPERTIES, "PropertiesChanged") | (PLAYER_INTERFACE, "Seeked"));
        if !is_players || header.path().is_none_or(|path| path.as_str() != PATH) {
            return Heard::Nothing;
        }
        let Some(p) = self.players.get_mut(sender.as_str()).filter(|p| p.known != Known::TooLarge) else { return Heard::Nothing };
        let body = signal.body();
        // A larger one is not opened: what the player answers to its read counts.
        if member.as_str() == "PropertiesChanged" && !kit_artwork::is_too_large(&body) && !rouge_bus::is_cut(signal) {
            let Ok((interface, Properties(values), Texts(without))) = body.deserialize::<(&str, Properties, Texts<'_>)>() else { return Heard::Nothing };
            // (A change of anything that is not read of a player has it not read again.)
            if interface == PLAYER_INTERFACE && (!values.is_empty() || without.iter().any(|name| TAKEN.contains(name))) {
                if let Some(status) = values.get("PlaybackStatus").and_then(string) {
                    p.says(Status::of(&status), &mut self.counts);
                }
            } else if p.known != Known::No {
                // One that did not answer may again, now that it speaks, whatever it says.
                return Heard::Nothing;
            }
        }
        Heard::Change(sender.to_string())
    }

    /// A player's answer. `is_last`: nothing it has said since has it read again.
    fn read(&mut self, owner: &str, answer: Answer, is_last: bool) {
        let Some(p) = self.players.get_mut(owner) else { return };
        let says = &answer.says;
        p.known = Known::Yes;
        p.app = answer.app;
        let status = says.get("PlaybackStatus").and_then(string).map_or(Status::Unknown, |s| Status::of(&s));
        if p.is_found && p.said == Status::Unknown {
            p.said = status;
        } else if is_last || p.said == Status::Unknown {
            // Its word too: nothing it has said is newer.
            p.says(status, &mut self.counts);
        }
        if status == Status::Playing {
            p.started = p.heard.take().or(p.started);
        }
        p.status = status;
        p.is_found = false;

        let metadata = says.get("Metadata").and_then(dict).unwrap_or_default();
        let identity = song(&metadata);
        if p.song_identity != Some(identity) {
            self.counts.song += 1;
            (p.song, p.song_identity) = (self.counts.song, Some(identity));
        }
        p.track_id = metadata.get("mpris:trackid").and_then(track_id);
        p.title = text(&metadata, "xesam:title", MAX_TEXT);
        p.artist = metadata.get("xesam:artist").and_then(|a| {
            let names: Vec<String> = match strings(a) {
                Some(list) => list.iter().filter_map(|s| clean(s, MAX_TEXT)).take(MAX_TEXT).collect(),
                None => string(a).and_then(|s| clean(&s, MAX_TEXT)).into_iter().collect(),
            };
            clean(&names.join(", "), MAX_TEXT)
        });
        p.artwork = Address::of(&metadata);
        p.length = metadata.get("mpris:length").and_then(number).and_then(believed_length);
        p.rate = says.get("Rate").map_or(1.0, believed_rate);
        p.position = says.get("Position").and_then(integer).and_then(|us| believed_position(us, p.length)).map(|us| (us, answer.at));
        let can = |key: &str| says.get(key).and_then(boolean) == Some(true);
        let is_controlled = says.get("CanControl").and_then(boolean) != Some(false);
        p.can = ["CanPlay", "CanPause", "CanGoNext", "CanGoPrevious", "CanSeek"].map(|key| is_controlled && can(key));
    }

    /// A player was not read: `known` is what is known of it now.
    fn not_read(&mut self, owner: &str, known: Known) {
        if let Some(p) = self.players.get_mut(owner) {
            p.known = known;
        }
    }

    /// The player shown, with its unique name; none while what is shown is not known, when nothing is
    /// asked of a player either.
    fn shown(&self) -> Option<(&str, &Player)> {
        if !self.is_known() {
            return None;
        }
        let read = || self.players.iter().filter(|(_, p)| p.known == Known::Yes);
        let first = |status: Option<Status>| read().filter(|(_, p)| status.is_none_or(|s| p.status == s)).min_by_key(|(_, p)| p.names.first());
        read()
            .filter(|(_, p)| p.started.is_some())
            .max_by_key(|(_, p)| p.started)
            .or_else(|| first(Some(Status::Playing)))
            .or_else(|| first(Some(Status::Paused)))
            .or_else(|| first(None))
            .map(|(owner, p)| (owner.as_str(), p))
    }

    /// The players that a pause of all is for: each that plays, by its answer or by its word since, and
    /// says that it can pause. And one that has not answered: it may play, and a pause leaves one that is
    /// paused already as it was.
    fn to_pause(&self) -> Vec<String> {
        let is_for = |p: &Player| match p.known {
            Known::Yes => p.can[1] && (p.status == Status::Playing || p.said == Status::Playing),
            Known::NotYet | Known::No => true,
            Known::TooLarge => false,
        };
        self.players.iter().filter(|(_, p)| is_for(p)).map(|(owner, _)| owner.clone()).collect()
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

    /// The song shown, with its picture's address.
    fn song(&self) -> Option<(Song, Option<Address>)> {
        let (owner, p) = self.shown()?;
        Some((Song { owner: owner.to_string(), player: p.id, track: p.song, identity: p.song_identity? }, p.artwork))
    }

    /// Whether the player shown is the one to show: every player there is kept and has answered, or
    /// one is playing.
    fn is_known(&self) -> bool {
        let is_any = |is: fn(&Player) -> bool| self.players.values().any(is);
        is_any(|p| p.known == Known::Yes && p.status == Status::Playing) || !self.is_over && !is_any(|p| p.known == Known::No)
    }

    /// The line now.
    fn line(&self) -> Line {
        if !self.is_known() {
            return Line { json: json!({ "source": SOURCE, "state": "unknown" }), position: None };
        }
        let mut position = None;
        let value = match self.shown().map(|(_, p)| p) {
            None => json!({
                "isPresent": false, "player": null, "track": null, "appId": null, "title": null, "artist": null, "state": null,
                "canPlay": false, "canPause": false, "canGoNext": false, "canGoPrevious": false, "canSeek": false,
                "length": null, "position": null,
            }),
            Some(p) => {
                position = p.position.map(|(us, at)| Carried { us, at, rate: p.moving_rate(), most: p.most() });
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
        Line { json: json!({ "source": SOURCE, "state": "value", "value": value }), position }
    }
}

impl Player {
    /// It says its state: a start is counted in the order of these.
    fn says(&mut self, status: Status, counts: &mut Counts) {
        if status != Status::Playing {
            self.heard = None;
        } else if self.said != Status::Playing {
            counts.start += 1;
            self.heard = Some(counts.start);
        }
        self.said = status;
    }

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
    let limit = length.map_or(MAX_SPAN_US, |l| (l + PAST_LENGTH_US).min(MAX_SPAN_US));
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

    fn answer(app: Option<String>, says: &HashMap<String, OwnedValue>, at: Instant) -> Answer {
        Answer { app, says: says.iter().map(|(name, v)| (name.clone(), v.try_clone().unwrap())).collect(), at }
    }

    /// The player of the connection `:1.n` answers.
    fn read(m: &mut Model, n: &str, status: &str, is_last: bool) {
        m.read(&format!(":1.{n}"), answer(app(n), &player(status, &format!("{n} song")), Instant::now()), is_last);
    }

    fn come(m: &mut Model, n: &str, is_found: bool) {
        assert!(m.name_owned(&format!("{PREFIX}.{n}"), &format!(":1.{n}"), is_found));
    }

    fn add(m: &mut Model, n: &str, status: &str, is_found: bool) {
        come(m, n, is_found);
        read(m, n, status, true);
    }

    /// It says that these properties have changed, and these without their value.
    fn change(n: &str, interface: &str, values: &[(&str, Value<'static>)], without: &[&str]) -> Message {
        let values: HashMap<&str, &Value<'static>> = values.iter().map(|(name, v)| (*name, v)).collect();
        let signal = Message::signal(PATH, PROPERTIES, "PropertiesChanged").unwrap().sender(format!(":1.{n}")).unwrap();
        signal.build(&(interface, values, without.to_vec())).unwrap()
    }

    /// It says its state.
    fn says(m: &mut Model, n: &str, status: &'static str) {
        assert_eq!(m.heard(&change(n, PLAYER_INTERFACE, &[("PlaybackStatus", Value::from(status))], &[])), Heard::Change(format!(":1.{n}")));
    }

    /// The app of the player shown.
    fn shown(m: &Model) -> String {
        line(m)["value"]["appId"].as_str().unwrap_or("nobody").replace("org.example.", "")
    }

    /// The line as written now.
    fn line(m: &Model) -> Json {
        let now = Instant::now();
        m.line().at(now)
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
        m.name_owned(&format!("{PREFIX}.a"), ":1.a", true);
        m.read(":1.a", answer(app("a"), props, at), true);
    }

    #[test]
    fn no_player_is_a_value() {
        let m = Model::default();
        assert_eq!(line(&m)["value"]["isPresent"], json!(false));
    }

    #[test]
    fn one_player_whole() {
        let mut m = Model::default();
        add(&mut m, "a", "Paused", true);
        assert_eq!(
            line(&m)["value"],
            json!({ "isPresent": true, "player": 1, "track": 1, "appId": "org.example.a", "title": "a song", "artist": "One, Two", "state": "paused",
                    "canPlay": true, "canPause": true, "canGoNext": false, "canGoPrevious": true, "canSeek": false, "length": null, "position": null })
        );
    }

    #[test]
    fn what_an_answer_leaves_out_is_not_there() {
        let t0 = Instant::now();
        let mut m = Model::default();
        let mut whole = track("Playing", "x", Some(Value::from(200_000_000i64)), Some(Value::from(5_000_000i64)), Some(Value::from(2.0f64)));
        let mut metadata = dict(&whole["Metadata"]).unwrap();
        metadata.insert("mpris:artUrl".to_string(), owned(Value::from("data:,a")));
        whole.insert("Metadata".to_string(), owned(Value::from(metadata)));
        one(&mut m, &whole, t0);
        let before = line(&m)["value"].clone();
        assert_eq!((before["title"].clone(), before["canPlay"].clone(), m.song().is_some_and(|(_, a)| a.is_some())), (json!("x"), json!(true), true));
        // The state alone: no song, and not the last one's anything.
        let state = ("PlaybackStatus".to_string(), owned(Value::from("Playing")));
        one(&mut m, &HashMap::from([state]), t0);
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
        let (state, position) = (("PlaybackStatus".to_string(), owned(Value::from("Playing"))), ("Position".to_string(), owned(Value::from(0i64))));
        one(&mut m, &HashMap::from([state, position]), t0);
        assert_eq!(m.line().at(t0)["value"]["position"], json!({ "seconds": 0.0, "rate": 1.0 }));
        // And its state.
        one(&mut m, &HashMap::new(), t0);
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
        let tracks = songs.map(|song| {
            one(&mut m, &song, Instant::now());
            m.song().unwrap().0.track
        });
        assert_eq!(tracks, [1, 2, 3, 4, 4]);
    }

    #[test]
    fn what_a_player_says_only_has_it_read_again() {
        let mut m = Model::default();
        add(&mut m, "a", "Playing", false);
        let before = line(&m);
        let again = Heard::Change(":1.a".to_string());
        let paused = || ("PlaybackStatus", Value::from("Paused"));
        assert_eq!(m.heard(&change("a", PLAYER_INTERFACE, &[paused()], &[])), again);
        assert_eq!(m.heard(&change("a", PLAYER_INTERFACE, &[("Volume", Value::from(0.5f64)), ("Metadata", Value::from("no such thing"))], &[])), again);
        assert_eq!(m.heard(&change("a", PLAYER_INTERFACE, &[], &["Metadata"])), again, "changed, with no value");
        let seek = |n: &str| Message::signal(PATH, PLAYER_INTERFACE, "Seeked").unwrap().sender(format!(":1.{n}")).unwrap().build(&(7i64,)).unwrap();
        assert_eq!(m.heard(&seek("a")), again);
        assert_eq!(line(&m), before);
        // What is not read of it, and nobody's.
        for nothing in [
            change("a", PLAYER_INTERFACE, &[("Volume", Value::from(0.5f64))], &["Shuffle"]),
            change("a", PREFIX, &[("Identity", Value::from("Other")), paused()], &[]),
            change("b", PLAYER_INTERFACE, &[paused()], &[]),
            seek("b"),
            Message::signal(PATH, PROPERTIES, "PropertiesChanged").unwrap().sender(":1.a").unwrap().build(&("not", "that")).unwrap(),
        ] {
            assert_eq!(m.heard(&nothing), Heard::Nothing, "{nothing:?}");
        }
        // One that did not answer is asked again, whatever it says.
        m.not_read(":1.a", Known::No);
        assert_eq!(m.heard(&change("a", PLAYER_INTERFACE, &[("Volume", Value::from(0.5f64))], &[])), again);
        // But its state is its own interface's to say.
        assert_eq!(m.heard(&change("a", PREFIX, &[("PlaybackStatus", Value::from("Playing"))], &[])), again);
        assert_eq!(m.heard(&change("a", PLAYER_INTERFACE, &[paused()], &[])), again);
        assert_eq!(m.heard(&change("a", PREFIX, &[("PlaybackStatus", Value::from("Playing"))], &[])), again);
        assert_eq!((m.players[":1.a"].said, m.players[":1.a"].heard), (Status::Paused, None));
    }

    #[test]
    fn more_than_any_player_says_is_not_opened() {
        let mut m = Model::default();
        add(&mut m, "a", "Paused", false);
        let playing = |size: usize| change("a", PLAYER_INTERFACE, &[("PlaybackStatus", Value::from("Playing")), ("Metadata", Value::from("x".repeat(size)))], &[]);
        assert_eq!(m.heard(&playing(MAX_BODY)), Heard::Change(":1.a".to_string()), "it is read, and its answer counts");
        assert_eq!(m.players[":1.a"].said, Status::Paused);
        m.heard(&playing(MAX_BODY - 4096));
        assert_eq!(m.players[":1.a"].said, Status::Playing);
        // Its answer was too large: it is as if it were not there, and is asked no more.
        m.not_read(":1.a", Known::TooLarge);
        assert_eq!(m.heard(&playing(1)), Heard::Nothing);
        assert_eq!(line(&m)["value"]["isPresent"], json!(false));
        assert!(m.name_lost(&format!("{PREFIX}.a"), ":1.a"));
        assert!(m.name_owned(&format!("{PREFIX}.a"), ":1.a", false), "once it has gone it may come again");
    }

    #[test]
    fn only_the_bus_says_who_owns_a_name() {
        let mut m = Model::default();
        let owner = |sender: &str, name: &str| {
            let signal = Message::signal("/org/freedesktop/DBus", BUS, "NameOwnerChanged").unwrap().sender(sender).unwrap();
            signal.build(&(name, ":1.1", "")).unwrap()
        };
        let name = format!("{PREFIX}.a");
        assert_eq!(m.heard(&owner(BUS, &name)), Heard::Owner { name: name.clone(), old: ":1.1".into(), new: String::new() });
        assert_eq!(m.heard(&owner(":1.9", &name)), Heard::Nothing);
        // The namespace's own name is no player's.
        assert_eq!(m.heard(&owner(BUS, PREFIX)), Heard::Nothing);
    }

    #[test]
    fn a_player_that_comes_back_on_its_connection_is_another() {
        let mut m = Model::default();
        add(&mut m, "a", "Paused", true);
        let before = m.who(":1.a").expect("a player");
        // A second name, and one of the two lost: the same player.
        assert!(!m.name_owned(&format!("{PREFIX}.a.instance1"), ":1.a", false));
        assert!(!m.name_lost(&format!("{PREFIX}.a"), ":1.a") && !m.name_lost(PREFIX, ":1.a"));
        assert!(m.is_kept(&before));
        // The last one lost, and one taken again: another, not read yet.
        assert!(m.name_lost(&format!("{PREFIX}.a.instance1"), ":1.a"));
        assert!(!m.is_kept(&before) && m.who(":1.a").is_none());
        come(&mut m, "a", false);
        assert!(!m.is_kept(&before) && m.who(":1.a").is_some_and(|now| now.id != before.id));
        assert_eq!(line(&m)["value"]["isPresent"], json!(false));
    }

    #[test]
    fn the_last_to_start_playing_is_shown_and_the_next_when_it_goes() {
        let mut m = Model::default();
        add(&mut m, "b", "Playing", true);
        add(&mut m, "a", "Paused", true);
        // None seen to start: the first playing one.
        assert_eq!(shown(&m), "b");
        read(&mut m, "a", "Playing", true);
        assert_eq!(shown(&m), "a");
        // Paused, it is still the last to have started.
        read(&mut m, "a", "Paused", true);
        assert_eq!(shown(&m), "a");
        m.name_lost(&format!("{PREFIX}.a"), ":1.a");
        assert_eq!(shown(&m), "b");
        // A player that comes playing has just started.
        add(&mut m, "c", "Playing", false);
        assert_eq!(shown(&m), "c");
    }

    #[test]
    fn the_last_to_start_is_the_last_to_say_so_whoever_answers_first() {
        let two = || {
            let mut m = Model::default();
            add(&mut m, "a", "Paused", false);
            add(&mut m, "b", "Paused", false);
            m
        };
        for order in [["a", "b"], ["b", "a"]] {
            let mut m = two();
            says(&mut m, "a", "Playing");
            says(&mut m, "b", "Playing");
            // Said again, with a new song say, is no start.
            says(&mut m, "a", "Playing");
            order.iter().for_each(|n| read(&mut m, n, "Playing", true));
            assert_eq!(shown(&m), "b", "{order:?}");
            // Stopped and started again, within one read: the last once more.
            says(&mut m, "a", "Paused");
            says(&mut m, "a", "Playing");
            read(&mut m, "a", "Playing", true);
            assert_eq!(shown(&m), "a", "{order:?}");
        }
        // An answer from before it said so, which comes after another has started: it is not taken for
        // a stop, nor the next answer for a start.
        let mut m = two();
        says(&mut m, "a", "Playing");
        says(&mut m, "b", "Playing");
        read(&mut m, "b", "Playing", true);
        read(&mut m, "a", "Paused", false);
        read(&mut m, "a", "Playing", true);
        assert_eq!(shown(&m), "b");
        // One that said so and had stopped by the time it answered: its next start is its own.
        let mut m = two();
        says(&mut m, "a", "Playing");
        read(&mut m, "a", "Paused", true);
        read(&mut m, "b", "Playing", true);
        read(&mut m, "a", "Playing", true);
        assert_eq!(shown(&m), "a");
    }

    #[test]
    fn an_answer_older_than_its_last_word_is_no_start() {
        let mut m = Model::default();
        add(&mut m, "a", "Paused", false);
        add(&mut m, "b", "Paused", false);
        // It starts, another does, and it pauses, all before its first answer comes.
        says(&mut m, "a", "Playing");
        says(&mut m, "b", "Playing");
        says(&mut m, "a", "Paused");
        read(&mut m, "a", "Playing", false);
        read(&mut m, "b", "Playing", true);
        read(&mut m, "a", "Paused", true);
        assert_eq!(shown(&m), "b");
        // A start that is never said is counted by the last answer, whatever an older one showed.
        read(&mut m, "a", "Playing", false);
        assert_eq!(shown(&m), "b");
        read(&mut m, "a", "Playing", true);
        assert_eq!(shown(&m), "a");
        // One that comes, and says other things during its first read, has started by that answer.
        come(&mut m, "c", false);
        read(&mut m, "c", "Playing", false);
        assert_eq!(shown(&m), "c");
    }

    #[test]
    fn nothing_is_asked_of_a_player_while_none_is_known() {
        let mut m = Model::default();
        add(&mut m, "a", "Paused", false);
        assert!(m.shown_id().is_some());
        come(&mut m, "slow", false);
        m.not_read(":1.slow", Known::No);
        assert_eq!((m.shown_id(), m.shown().is_none()), (None, true));
    }

    #[test]
    fn one_with_more_names_than_are_kept_is_looked_for_when_they_have_gone() {
        for (many, is_over) in [(MAX_NAMES_EACH, false), (MAX_NAMES_EACH + 1, true)] {
            let mut m = Model::default();
            let names: Vec<String> = (0..many).map(|i| format!("{PREFIX}.a{i:02}")).collect();
            names.iter().for_each(|name| assert_eq!(m.name_owned(name, ":1.a", false), *name == names[0]));
            let gone = names.iter().filter(|name| m.name_lost(name, ":1.a")).count();
            assert_eq!((gone, m.players.len(), m.is_over), (1, 0, is_over), "{many}");
        }
    }

    #[test]
    fn a_start_during_the_first_read_counts() {
        let mut m = Model::default();
        for n in ["a", "b"] {
            come(&mut m, n, true);
        }
        says(&mut m, "b", "Playing");
        for n in ["a", "b"] {
            read(&mut m, n, "Playing", true);
        }
        assert_eq!(shown(&m), "b", "a played before the helper");
    }

    #[test]
    fn one_that_does_not_answer_makes_unknown_unless_one_plays() {
        let mut m = Model::default();
        add(&mut m, "a", "Paused", false);
        // One that has come and not answered yet hides nothing.
        come(&mut m, "slow", false);
        assert_eq!(shown(&m), "a");
        m.not_read(":1.slow", Known::No);
        assert_eq!((line(&m), m.song().is_none()), (json!({ "source": SOURCE, "state": "unknown" }), true));
        // One plays: the last to start is shown, be it another.
        add(&mut m, "b", "Playing", false);
        read(&mut m, "a", "Playing", true);
        read(&mut m, "a", "Paused", true);
        assert_eq!((shown(&m), m.song().is_some()), ("a".to_string(), true));
        // What one that answered before said is not known any more.
        m.not_read(":1.b", Known::No);
        assert_eq!(line(&m)["state"], "unknown");
        m.not_read(":1.a", Known::No);
        read(&mut m, "b", "Playing", true);
        read(&mut m, "slow", "Paused", true);
        assert_eq!(shown(&m), "b");
    }

    #[test]
    fn past_the_cap() {
        let mut m = Model::default();
        for i in 0..MAX_PLAYERS {
            add(&mut m, &format!("p{i:02}"), "Stopped", true);
        }
        assert!(!m.is_over);
        assert!(!m.name_owned(&format!("{PREFIX}.extra"), ":1.extra", false));
        assert!(m.is_over && line(&m)["state"] == "unknown");
        read(&mut m, "p07", "Playing", true);
        assert_eq!(shown(&m), "p07");
        // A name more of one kept is no player more, and only so many are kept.
        for i in 0..100 {
            assert!(!m.name_owned(&format!("{PREFIX}.more{i}"), ":1.p07", false));
        }
        assert_eq!((m.players.len(), m.players[":1.p07"].names.len()), (MAX_PLAYERS, MAX_NAMES_EACH));
    }

    #[test]
    fn text_is_cleaned_and_cut() {
        assert_eq!(clean("a\u{0}b\nc\u{85}d\u{2028}e", 100).as_deref(), Some("a b c d e"));
        assert_eq!(clean("\u{202e}evil\u{2066}x\u{2069}\u{200f}\u{61c}", 100).as_deref(), Some("evilx"));
        assert_eq!(clean(" \t\u{202e}\n ", 100), None);
        assert_eq!(clean(&"é".repeat(10_000), MAX_TEXT).map(|s| s.chars().count()), Some(MAX_TEXT));
    }

    #[test]
    fn writes_are_read_whole() {
        assert_eq!(parse_write(br#"{"write":"player.current","id":3,"value":{"action":"next","player":2}}"#).unwrap(), (3, Asked::Press(Action::Next, 2)));
        assert_eq!(parse_write(br#"{"write":"player.current","id":3,"value":{"action":"pauseAll"}}"#).unwrap(), (3, Asked::PauseAll));
        assert!(matches!(parse_write(br#"{"write":"player.current","id":3,"value":{"action":"next"}}"#), Err((Some(3), _))));
        assert!(matches!(parse_write(br#"{"write":"player.current","id":3,"value":{"action":"stop","player":1}}"#), Err((Some(3), _))));
        assert!(matches!(parse_write(b"nope"), Err((None, _))));
        let seek = |rest: &str| parse_write(format!(r#"{{"write":"player.current","id":3,"value":{{"action":"seek","player":2{rest}}}}}"#).as_bytes());
        assert_eq!(seek(r#","track":7,"seconds":90.5"#).unwrap(), (3, Asked::Press(Action::Seek { track: 7, us: 90_500_000 }, 2)));
        assert_eq!(seek(r#","track":7,"seconds":1e300"#).unwrap().1, Asked::Press(Action::Seek { track: 7, us: MAX_SPAN_US }, 2));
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
        add(&mut m, "a", "Playing", false);
        let (_, p) = m.shown().unwrap();
        assert!(Action::Next.is_for(p.id, p) && Action::Seek { track: p.song, us: 0 }.is_for(p.id, p));
        assert!(!Action::Next.is_for(p.id + 1, p) && !Action::Seek { track: p.song + 1, us: 0 }.is_for(p.id, p));
    }

    #[test]
    fn a_pause_of_all_is_for_those_that_play_and_those_not_known() {
        let mut m = Model::default();
        for (n, status) in [("a", "Playing"), ("b", "Paused"), ("c", "Playing"), ("d", "Stopped"), ("e", "Paused"), ("f", "Playing")] {
            add(&mut m, n, status, false);
        }
        come(&mut m, "g", false);
        // Its last word, which no answer has shown yet.
        says(&mut m, "e", "Playing");
        m.players.get_mut(":1.f").unwrap().can[1] = false;
        come(&mut m, "h", false);
        m.players.get_mut(":1.h").unwrap().known = Known::TooLarge;
        let mut owners = m.to_pause();
        owners.sort();
        assert_eq!(owners, [":1.a", ":1.c", ":1.e", ":1.g"]);
    }

    #[test]
    fn the_position_is_carried_to_the_line() {
        let t0 = Instant::now();
        let mut m = Model::default();
        let props = |status: &str, us: i64| track(status, "x", Some(Value::from(200_000_000i64)), Some(Value::from(us)), Some(Value::from(1.0f64)));
        one(&mut m, &props("Playing", 30_000_000), t0);
        let later = t0 + Duration::from_millis(2500);
        let l = m.line();
        assert_eq!(l.at(later)["value"]["length"], json!(200.0));
        assert_eq!(l.at(later)["value"]["position"], json!({ "seconds": 32.5, "rate": 1.0 }));
        // The same answer is the same line, whenever it is offered. Carried no further than the length.
        assert_eq!(l.key(), m.line().key());
        assert_eq!(l.at(later + Duration::from_secs(1000))["value"]["position"]["seconds"], json!(200.0));
        // Paused it stays, and the same place answered again later is the same line.
        one(&mut m, &props("Paused", 32_500_000), later);
        let l = m.line();
        assert_eq!(l.at(later + Duration::from_secs(60))["value"]["position"], json!({ "seconds": 32.5, "rate": 0.0 }));
        one(&mut m, &props("Paused", 32_500_000), later + Duration::from_secs(9));
        assert_eq!(l.key(), m.line().key());
        one(&mut m, &props("Paused", 32_600_000), later + Duration::from_secs(9));
        assert_ne!(l.key(), m.line().key());
        // While it plays the moment tells: the same place later is another.
        one(&mut m, &props("Playing", 32_500_000), later);
        let l = m.line();
        one(&mut m, &props("Playing", 32_500_000), later + Duration::from_secs(9));
        assert_ne!(l.key(), m.line().key());
    }

    #[test]
    fn a_rate_is_believed_from_a_tenth_to_ten() {
        let t0 = Instant::now();
        for (rate, taken) in [(Value::from(2.0f64), 2.0), (Value::from(0.0f64), 1.0), (Value::from(-1.0f64), 1.0), (Value::from(1e9f64), 1.0),
                              (Value::from(f64::NAN), 1.0), (Value::from(f64::INFINITY), 1.0), (Value::from(2i32), 1.0)] {
            let mut m = Model::default();
            one(&mut m, &track("Playing", "x", None, Some(Value::from(0i64)), Some(rate)), t0);
            assert_eq!(m.line().at(t0)["value"]["position"]["rate"], json!(taken));
        }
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
        // A track of a week has no more than a week.
        let mut m = Model::default();
        one(&mut m, &track("Paused", "x", Some(Value::from(week)), Some(Value::from(week + 1)), None), t0);
        assert_eq!((line(&m)["value"]["length"].clone(), line(&m)["value"]["position"].clone()), (json!(604_800.0), Json::Null));
        // With no length (a stream), a position up to a week.
        let mut m = Model::default();
        one(&mut m, &track("Paused", "x", None, Some(Value::from(week + 1)), None), t0);
        assert_eq!(line(&m)["value"]["position"], Json::Null);
        let mut m = Model::default();
        one(&mut m, &track("Paused", "x", None, Some(Value::from(3_600_000_000i64)), None), t0);
        assert_eq!(line(&m)["value"]["position"], json!({ "seconds": 3600.0, "rate": 0.0 }));
    }

    #[test]
    fn a_bus_that_ends_before_its_list_is_a_try_that_failed() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(async {
            // It takes what it is asked and never answers, so that only the signals' end is there.
            let (ours, _bus) = tokio::net::UnixStream::pair().unwrap();
            let conn = zbus::connection::Builder::authenticated_socket(ours, "0123456789abcdef0123456789abcdef").unwrap().build().await.unwrap();
            let (_app, mut input) = channel(MAX_WAITING);
            let outside = Arc::new(Outside { group_of: |_| None, units: "/".into(), space: "/".into(), space_owner: 0, computer: "/".into(), computer_owner: 0, notices: "/".into(), decoder: "/".into() });
            let failure = follow(&conn, stream::empty().boxed(), &mut input, &outside, &mut BeforeBus::default()).await;
            assert_eq!(failure.map(|failure| failure.state), Some("unknown"));
        });
    }
}
