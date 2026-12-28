//! The source `player.artwork`: the picture of the song that `player.current` shows, asked of a
//! program of its own (`kit-artwork`, ../../artwork), which finds it and has it decoded in
//! confinement. This side decides when to ask, and touches no address and no picture's file.
//!
//! The program is started by a socket of the account's service manager, one run a connection. The
//! request is a line: the player's unique name, and the song and address wanted, as numbers
//! (kit_artwork::song). The answer is `picture` on a line and the pixels; `none` on a line; or
//! `changed`: the player, read again, says something else, so there is nothing to show for what was
//! asked. No whole answer is `none`.
//!
//! After `changed` the player's own word is the next request, and nearly always comes at once. For
//! one that goes on to another song and never says so, it would never come: with no word in a
//! second, the player is read again and asked once more, by what it said then. A second `changed`
//! is final until the player itself says another song.
//!
//! When it is asked (kit/docs/proposals/now-playing-artwork.md, "When a picture is asked for"):
//! at a new song or a new address for the same one, one run at a time, the latest wish waiting; for
//! each player three starts at once and then one a second, of twenty places that come back one every
//! three seconds, and ten for one song; and for all players together thirty places that come back one
//! every two seconds. While the song is the same its picture stays until another has come. The last
//! eight pictures are kept, in memory only.
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use futures_lite::future;
use kit_artwork::song::{self, Digest, Metadata, Wanted};
use serde_json::{Value as Json, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::oneshot;
use tokio::time::Instant;

pub const SOURCE: &str = "player.artwork";

/// The socket, in the account's runtime folder.
const SOCKET: &str = "rouge-now-playing/artwork";
/// The side of the square answered, in pixels, and its length: 4 bytes a pixel.
const SIDE: usize = 128;
const PIXELS: usize = SIDE * SIDE * 4;
const HEAD: &[u8] = b"picture\n";
const CHANGED: &[u8] = b"changed\n";
/// The most a run may take, its end by the service manager in it (6 s).
const RUN_LIMIT: Duration = Duration::from_secs(7);

/// For each player: three starts at once and then one a second, of twenty places that come back one
/// by one, so that whoever has gone through a long list soon has the last song's picture.
const FOR_PLAYER: [Places; 2] = [Places::new(3, 1), Places::new(20, 3)];
/// For all players together: more than one alone can take, so that it leaves some.
const FOR_ALL: Places = Places::new(30, 2);
/// The most starts for one song.
const MAX_FOR_SONG: u32 = 10;
/// After an answer of none for a file, which its player may not have written yet: asked again a
/// second after the first answer, and two after the second.
const AGAIN: [Duration; 2] = [Duration::from_secs(1), Duration::from_secs(2)];
/// After an answer of changed: how long the player has to say the change itself.
const ITS_WORD: Duration = Duration::from_secs(1);
/// The pictures kept.
const MAX_KEPT: usize = 8;

/// A song of a player, as far as its picture is concerned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Song {
    /// The player's unique name on the bus.
    pub owner: String,
    /// The player's number, as `player.current` gives it.
    pub player: u64,
    /// The song's number, as `player.current` gives it.
    pub track: u64,
    /// What the player says the song is, as one number: the same again when it is played again.
    pub identity: Digest,
}

/// What a player names a picture by, kept as a number: it can be a megabyte of text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Address {
    pub digest: Digest,
    /// `file:`, which may not be there yet.
    pub is_file: bool,
}

impl Address {
    /// The one a player names; none if it is longer than any that is followed.
    pub fn of(metadata: &Metadata) -> Option<Address> {
        let text = song::address(metadata)?;
        let is_file = text.get(..5).is_some_and(|s| s.eq_ignore_ascii_case("file:"));
        Some(Address { digest: Digest::of(text), is_file })
    }
}

/// What a picture is asked for by, and kept by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    owner: String,
    /// The player's number: another one for a player that went and came back under its unique name.
    player: u64,
    wanted: Wanted,
}

/// What a run gave.
#[derive(Debug, PartialEq)]
pub enum Answer {
    /// The pixels, in base64.
    Picture(String),
    None,
    /// The player said another song, or another address.
    Changed,
}

/// What to do now.
#[derive(Debug, PartialEq)]
pub enum Step {
    /// Start a run for this.
    Start(Key),
    /// End the run there is: its answer is wanted no longer. Its end is still to come.
    Cancel,
    /// Read the player of this unique name whole, then say so (`was_read`).
    Read(String),
    /// Nothing until this moment, if none comes first from outside.
    Wait(Option<Instant>),
}

struct Picture {
    /// A count, to tell two apart.
    number: u64,
    /// Base64, as written to the app.
    pixels: String,
}

/// Places for starts: `count` of them, and those taken come back one every `each`. How many are taken is
/// known by the moment when all are back.
#[derive(Clone, Copy)]
struct Places {
    count: u32,
    each: Duration,
}

impl Places {
    const fn new(count: u32, seconds: u64) -> Places {
        Places { count, each: Duration::from_secs(seconds) }
    }

    /// When one is free.
    fn free_at(&self, all_back: Instant) -> Option<Instant> {
        all_back.checked_sub(self.each * (self.count - 1))
    }
}

#[derive(Default)]
pub struct Asker {
    song: Option<Song>,
    address: Option<Address>,
    /// The song's.
    picture: Option<Arc<Picture>>,
    /// When the address is to be asked, and how many times it has been.
    due: Option<(Instant, usize)>,
    /// What the run there is was started for, how many times that had been asked, and whether it is
    /// canceled.
    running: Option<(Key, usize, bool)>,
    /// After an answer of changed: when the player is read whole, if it says nothing before.
    read_at: Option<Instant>,
    /// It was read whole for that, and has said no other song since: no second time.
    is_read: bool,
    /// That read has not ended.
    is_reading: bool,
    kept: VecDeque<(Key, Arc<Picture>)>,
    count: u64,
    for_song: u32,
    /// When all of FOR_PLAYER are back, for each player that has some taken, by its unique name.
    of_players: HashMap<String, [Instant; 2]>,
    /// When all of FOR_ALL are back.
    of_all: Option<Instant>,
}

impl Asker {
    /// What is shown now: its song and the address of its picture, or nothing.
    pub fn want(&mut self, shown: Option<(Song, Option<Address>)>, now: Instant) {
        let (song, address) = shown.unzip();
        if song.as_ref().map(|s| s.player) != self.song.as_ref().map(|s| s.player) {
            self.is_read = false;
            self.is_reading = false;
        }
        if song != self.song {
            self.song = song;
            self.address = None;
            self.picture = None;
            self.due = None;
            self.read_at = None;
            self.for_song = 0;
        }
        let address = address.flatten();
        if address == self.address {
            return;
        }
        self.address = address;
        self.due = None;
        self.read_at = None;
        if let Some(key) = self.key() {
            match self.kept.iter().position(|(k, _)| *k == key).and_then(|i| self.kept.remove(i)) {
                Some(kept) => {
                    self.picture = Some(kept.1.clone());
                    self.kept.push_front(kept);
                }
                None => self.due = Some((now, 0)),
            }
        }
    }

    fn key(&self) -> Option<Key> {
        let song = self.song.as_ref()?;
        let wanted = Wanted { song: song.identity, address: self.address?.digest };
        Some(Key { owner: song.owner.clone(), player: song.player, wanted })
    }

    /// The player shown said another song or address, or is another: by itself, not by what was
    /// read of it for `Step::Read`.
    pub fn said_another(&mut self) {
        self.is_read = false;
    }

    /// Whether the player of this unique name is being read for `Step::Read`.
    pub fn is_reading(&self, owner: &str) -> bool {
        self.is_reading && self.song.as_ref().is_some_and(|s| s.owner == owner)
    }

    /// The read for `Step::Read` ended. What the player said, if it answered, is given to `want`
    /// after this.
    pub fn was_read(&mut self, is_answered: bool, now: Instant) {
        self.is_reading = false;
        if is_answered && self.is_read && self.running.is_none() && self.address.is_some() {
            self.due = Some((now, 0));
        }
    }

    pub fn next(&mut self, now: Instant) -> Step {
        let key = self.key();
        if let Some((running, _, is_canceled)) = &mut self.running {
            if !*is_canceled && key.as_ref() != Some(&*running) {
                *is_canceled = true;
                return Step::Cancel;
            }
            return Step::Wait(None);
        }
        if let (Some(at), Some(song)) = (self.read_at, &self.song) {
            if at > now {
                return Step::Wait(Some(at));
            }
            self.read_at = None;
            self.is_read = true;
            self.is_reading = true;
            return Step::Read(song.owner.clone());
        }
        let (Some(key), Some((due, asked))) = (key, self.due) else { return Step::Wait(None) };
        if self.for_song >= MAX_FOR_SONG {
            self.due = None;
            return Step::Wait(None);
        }
        self.of_players.retain(|_, all_back| all_back.iter().any(|at| *at > now));
        let [first, second] = self.of_players.get(&key.owner).map_or([now; 2], |all_back| all_back.map(|at| at.max(now)));
        let mut taken = [(FOR_PLAYER[0], first), (FOR_PLAYER[1], second), (FOR_ALL, self.of_all.map_or(now, |at| at.max(now)))];
        let from = taken.iter().filter_map(|(places, all_back)| places.free_at(*all_back)).fold(due, Instant::max);
        if from > now {
            return Step::Wait(Some(from));
        }
        for (places, all_back) in &mut taken {
            *all_back += places.each;
        }
        let [(_, first), (_, second), (_, all)] = taken;
        self.of_players.insert(key.owner.clone(), [first, second]);
        self.of_all = Some(all);
        self.for_song += 1;
        self.due = None;
        self.running = Some((key.clone(), asked, false));
        Step::Start(key)
    }

    /// The run ended.
    pub fn ended(&mut self, answer: Answer, now: Instant) {
        let Some((key, asked, is_canceled)) = self.running.take() else { return };
        if is_canceled || self.key().as_ref() != Some(&key) {
            return;
        }
        // For the same song said once more meanwhile: this is its answer too.
        self.due = None;
        match answer {
            Answer::Picture(pixels) => {
                self.count += 1;
                let picture = Arc::new(Picture { number: self.count, pixels });
                self.picture = Some(picture.clone());
                self.kept.push_front((key, picture));
                self.kept.truncate(MAX_KEPT);
            }
            Answer::None if self.address.is_some_and(|a| a.is_file) => self.due = AGAIN.get(asked).map(|after| (now + *after, asked + 1)),
            Answer::Changed if !self.is_read => self.read_at = Some(now + ITS_WORD),
            Answer::None | Answer::Changed => {}
        }
    }

    /// What tells two lines apart, and is cheap to compare: the player, the song and its picture's
    /// number.
    pub fn shown(&self) -> (Option<u64>, Option<u64>, Option<u64>) {
        (self.song.as_ref().map(|s| s.player), self.song.as_ref().map(|s| s.track), self.picture.as_ref().map(|p| p.number))
    }

    pub fn line(&self) -> Json {
        json!({ "source": SOURCE, "state": "value", "value": {
            "player": self.song.as_ref().map(|s| s.player),
            "track": self.song.as_ref().map(|s| s.track),
            "side": SIDE,
            "pixels": self.picture.as_ref().map(|p| p.pixels.as_str()),
        } })
    }
}

/// Whether the app watches the artwork, if the line says which sources it watches.
pub fn is_watched(line: &[u8]) -> Option<bool> {
    let line: Json = serde_json::from_slice(line).ok()?;
    Some(line.get("watch")?.as_array()?.iter().any(|name| name == SOURCE))
}

/// One run. `cancel` sent, or dropped, asks the program to end; it is waited for, so that there is
/// never a second one beside it.
pub async fn run(key: Key, cancel: oneshot::Receiver<()>) -> Answer {
    let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") else { return Answer::None };
    let path = PathBuf::from(runtime).join(SOCKET);
    tokio::time::timeout(RUN_LIMIT, exchange(path, key, cancel)).await.unwrap_or(Answer::None)
}

async fn exchange(path: PathBuf, key: Key, cancel: oneshot::Receiver<()>) -> Answer {
    let mut connection = None;
    let asked = async { Some(ask(&mut connection, path, &key).await.unwrap_or(Answer::None)) };
    let canceled = async {
        let _ = cancel.await;
        None
    };
    // The cancel is looked at first: one that is there already means no connection at all.
    if let Some(answer) = future::or(canceled, asked).await {
        return answer;
    }
    // The program ends at this; its end closes the connection.
    if let Some(mut connection) = connection
        && connection.shutdown().await.is_ok()
    {
        let mut rest = [0; 4096];
        while connection.read(&mut rest).await.is_ok_and(|n| n > 0) {}
    }
    Answer::None
}

/// The request and its answer, the connection left in `connection` for whoever cancels this.
async fn ask(connection: &mut Option<UnixStream>, path: PathBuf, key: &Key) -> Option<Answer> {
    let connection = connection.insert(UnixStream::connect(path).await.ok()?);
    connection.write_all(format!("{} {}\n", key.owner, key.wanted).as_bytes()).await.ok()?;
    // One byte more than an answer is taken: there must be none.
    let mut answer = Vec::new();
    connection.take((HEAD.len() + PIXELS + 1) as u64).read_to_end(&mut answer).await.ok()?;
    Some(match answer.strip_prefix(HEAD) {
        Some(pixels) if pixels.len() == PIXELS => Answer::Picture(base64(pixels)),
        _ if answer == CHANGED => Answer::Changed,
        _ => Answer::None,
    })
}

pub fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let bits = three.iter().fold(0u32, |all, b| all << 8 | u32::from(*b)) << (8 * (3 - three.len()));
        for i in 0..4 {
            out.push(if i <= three.len() { LETTERS[(bits >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::zvariant::{OwnedValue, Value};

    fn digest(n: u64) -> Digest {
        Digest::of(&n.to_string())
    }

    fn song(player: u64, track: u64) -> Song {
        Song { owner: format!(":1.{player}"), player, track, identity: digest(track) }
    }

    fn file(address: u64) -> Option<Address> {
        Some(Address { digest: digest(address), is_file: true })
    }

    fn inside(address: u64) -> Option<Address> {
        Some(Address { digest: digest(address), is_file: false })
    }

    fn key(player: u64, song: u64, address: u64) -> Key {
        Key { owner: format!(":1.{player}"), player, wanted: Wanted { song: digest(song), address: digest(address) } }
    }

    fn start(player: u64, song: u64, address: u64) -> Step {
        Step::Start(key(player, song, address))
    }

    fn picture(pixels: &str) -> Answer {
        Answer::Picture(pixels.to_string())
    }

    fn pixels(asker: &Asker) -> Option<String> {
        asker.line()["value"]["pixels"].as_str().map(str::to_string)
    }

    const IDLE: Step = Step::Wait(None);
    const S: Duration = Duration::from_secs(1);

    #[test]
    fn a_song_is_asked_once_at_each_address_and_its_picture_stays() {
        let (mut a, t) = (Asker::default(), Instant::now());
        assert_eq!(a.next(t), IDLE);
        a.want(Some((song(1, 1), None)), t);
        assert_eq!(a.next(t), IDLE);
        a.want(Some((song(1, 1), inside(5))), t);
        assert_eq!((a.next(t), a.next(t)), (start(1, 1, 5), IDLE));
        a.ended(picture("A"), t);
        assert_eq!((pixels(&a).as_deref(), a.next(t + 9 * S)), (Some("A"), IDLE));
        // Again the same, then another address that gives nothing, then none at all.
        a.want(Some((song(1, 1), inside(5))), t);
        assert_eq!(a.next(t), IDLE);
        a.want(Some((song(1, 1), inside(6))), t);
        assert_eq!(a.next(t), start(1, 1, 6));
        assert_eq!(pixels(&a).as_deref(), Some("A"), "it stays while another is found");
        a.ended(Answer::None, t);
        a.want(Some((song(1, 1), None)), t);
        assert_eq!((pixels(&a).as_deref(), a.next(t + 9 * S)), (Some("A"), IDLE));
        // A new song has none of it.
        a.want(Some((song(1, 2), None)), t);
        assert_eq!((pixels(&a), a.shown()), (None, (Some(1), Some(2), None)));
        // Nor has another player with no song told apart by its number: its line is another.
        a.want(Some((song(2, 2), None)), t);
        assert_eq!(a.shown(), (Some(2), Some(2), None));
    }

    #[test]
    fn a_newer_wish_cancels_and_the_latest_is_served() {
        let (mut a, t) = (Asker::default(), Instant::now());
        a.want(Some((song(1, 1), inside(1))), t);
        assert_eq!(a.next(t), start(1, 1, 1));
        a.want(Some((song(1, 2), inside(2))), t);
        assert_eq!((a.next(t), a.next(t)), (Step::Cancel, IDLE));
        a.want(Some((song(1, 3), inside(3))), t);
        assert_eq!(a.next(t), IDLE, "the one canceled has not ended");
        a.ended(picture("1"), t);
        assert_eq!((pixels(&a), a.next(t)), (None, start(1, 3, 3)));
        a.ended(picture("3"), t);
        assert_eq!(pixels(&a).as_deref(), Some("3"));
        // Away and back during a run: the canceled answer is not taken, and it is asked again.
        a.want(Some((song(1, 4), inside(4))), t + 9 * S);
        assert_eq!(a.next(t + 9 * S), start(1, 4, 4));
        a.want(Some((song(1, 5), inside(5))), t + 9 * S);
        assert_eq!(a.next(t + 9 * S), Step::Cancel);
        a.want(Some((song(1, 4), inside(4))), t + 9 * S);
        a.ended(picture("4"), t + 9 * S);
        assert_eq!((pixels(&a), a.next(t + 9 * S)), (None, start(1, 4, 4)));
        // Nothing shown, or nobody watching.
        a.want(None, t + 9 * S);
        assert_eq!((a.next(t + 9 * S), a.shown()), (Step::Cancel, (None, None, None)));
    }

    #[test]
    fn a_file_not_there_is_asked_twice_more() {
        let (mut a, t) = (Asker::default(), Instant::now());
        a.want(Some((song(1, 1), file(1))), t);
        assert_eq!(a.next(t), start(1, 1, 1));
        a.ended(Answer::None, t);
        assert_eq!(a.next(t), Step::Wait(Some(t + S)));
        assert_eq!(a.next(t + S), start(1, 1, 1));
        a.ended(Answer::None, t + S);
        assert_eq!(a.next(t + S), Step::Wait(Some(t + 3 * S)));
        assert_eq!(a.next(t + 3 * S), start(1, 1, 1));
        a.ended(Answer::None, t + 3 * S);
        assert_eq!(a.next(t + 60 * S), IDLE);
    }

    #[test]
    fn a_player_that_said_another_song_has_no_picture_and_its_own_word_is_the_next_request() {
        let (mut a, t) = (Asker::default(), Instant::now());
        a.want(Some((song(1, 1), file(1))), t);
        assert_eq!(a.next(t), start(1, 1, 1));
        a.ended(Answer::Changed, t);
        assert_eq!((pixels(&a), a.next(t)), (None, Step::Wait(Some(t + S))));
        a.said_another();
        a.want(Some((song(1, 2), file(2))), t + S / 2);
        assert_eq!(a.next(t + S / 2), start(1, 2, 2));
        a.ended(picture("2"), t + S / 2);
        assert_eq!((pixels(&a).as_deref(), a.next(t + 9 * S)), (Some("2"), IDLE), "and it is not read");
        // The first song kept nothing.
        a.want(Some((song(1, 1), file(1))), t + 9 * S);
        assert_eq!((pixels(&a), a.next(t + 9 * S)), (None, start(1, 1, 1)));
    }

    #[test]
    fn a_player_silent_after_changed_is_read_once_and_asked_once_more() {
        let after_a_read = |read: (Song, Option<Address>)| {
            let (mut a, t) = (Asker::default(), Instant::now());
            a.want(Some((song(1, 1), file(1))), t);
            assert_eq!(a.next(t), start(1, 1, 1));
            a.ended(Answer::Changed, t);
            assert_eq!((a.next(t + S), a.next(t + S)), (Step::Read(":1.1".into()), IDLE));
            assert!(a.is_reading(":1.1") && !a.is_reading(":1.2"));
            a.was_read(true, t + S);
            assert!(!a.is_reading(":1.1"));
            a.want(Some(read), t + S);
            (a, t + S)
        };
        // What it said when read is another song, or the same; and a second changed is final.
        for n in [2, 1] {
            let (mut a, t) = after_a_read((song(1, n), file(n)));
            assert_eq!(a.next(t), start(1, n, n));
            a.ended(picture("A"), t);
            assert_eq!((pixels(&a).as_deref(), a.next(t + 60 * S)), (Some("A"), IDLE));
            let (mut a, t) = after_a_read((song(1, n), file(n)));
            assert_eq!(a.next(t), start(1, n, n));
            a.ended(Answer::Changed, t);
            assert_eq!((pixels(&a), a.next(t + 60 * S)), (None, IDLE), "final");
            // Until the player itself says another.
            a.said_another();
            a.want(Some((song(1, 3), file(3))), t + 60 * S);
            assert_eq!(a.next(t + 60 * S), start(1, 3, 3));
            a.ended(Answer::Changed, t + 60 * S);
            assert_eq!(a.next(t + 61 * S), Step::Read(":1.1".into()));
        }
        // Read, and by that another player is the one shown: it has its own time.
        let (mut a, t) = after_a_read((song(2, 2), file(2)));
        assert_eq!(a.next(t), start(2, 2, 2));
        a.ended(Answer::Changed, t);
        assert_eq!(a.next(t + S), Step::Read(":1.2".into()));
        // Read, and now it names no picture.
        let (mut a, t) = after_a_read((song(1, 1), None));
        assert_eq!(a.next(t + 60 * S), IDLE);
        // Another song said while it is being read: that one is asked for, and once.
        let (mut a, t) = (Asker::default(), Instant::now());
        a.want(Some((song(1, 1), file(1))), t);
        assert_eq!(a.next(t), start(1, 1, 1));
        a.ended(Answer::Changed, t);
        assert_eq!(a.next(t + S), Step::Read(":1.1".into()));
        a.said_another();
        a.want(Some((song(1, 2), file(2))), t + S);
        assert_eq!(a.next(t + S), start(1, 2, 2));
        a.ended(picture("2"), t + S);
        a.was_read(true, t + S);
        a.want(Some((song(1, 2), file(2))), t + S);
        assert_eq!((pixels(&a).as_deref(), a.next(t + 60 * S)), (Some("2"), IDLE));
        // The player goes while it is being read for that: the read is nothing to the next one.
        let (mut a, t) = (Asker::default(), Instant::now());
        a.want(Some((song(1, 1), file(1))), t);
        assert_eq!(a.next(t), start(1, 1, 1));
        a.ended(Answer::Changed, t);
        assert_eq!(a.next(t + S), Step::Read(":1.1".into()));
        a.want(Some((song(2, 2), file(2))), t + S);
        assert!(!a.is_reading(":1.1") && !a.is_reading(":1.2"));
        // It did not answer: nothing is asked by what it said before.
        let (mut a, t) = (Asker::default(), Instant::now());
        a.want(Some((song(1, 1), file(1))), t);
        assert_eq!(a.next(t), start(1, 1, 1));
        a.ended(Answer::Changed, t);
        assert_eq!(a.next(t + S), Step::Read(":1.1".into()));
        a.was_read(false, t + S);
        assert_eq!(a.next(t + 60 * S), IDLE);
    }

    #[test]
    fn a_cancel_that_is_there_already_makes_no_connection() {
        let path = std::env::temp_dir().join(format!("kit-artwork-test-{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let listening = std::os::unix::net::UnixListener::bind(&path).unwrap();
        listening.set_nonblocking(true).unwrap();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        // Whether it ended by itself (nothing answers here), and whether it connected.
        let run = |is_canceled: bool| {
            let (end, cancel) = oneshot::channel();
            let end = (!is_canceled).then_some(end);
            let has_ended = runtime.block_on(async {
                tokio::time::timeout(Duration::from_millis(200), exchange(path.clone(), key(1, 1, 1), cancel)).await.is_ok()
            });
            drop(end);
            let has_connected = match listening.accept() {
                Ok(_) => true,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => false,
                Err(e) => panic!("{e}"),
            };
            (has_ended, has_connected)
        };
        assert_eq!((run(false), run(true)), ((false, true), (true, false)));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_player_has_three_at_once_then_one_a_second_and_ten_for_a_song() {
        let (mut a, t) = (Asker::default(), Instant::now());
        let mut at = Vec::new();
        for i in 0..12 {
            a.want(Some((song(1, 1), inside(i))), t);
            let mut now = t + at.last().copied().unwrap_or(Duration::ZERO);
            loop {
                match a.next(now) {
                    Step::Start(_) => break at.push(now - t),
                    Step::Wait(Some(until)) => now = until,
                    other => break assert_eq!((other, i >= 10), (IDLE, true)),
                }
            }
            a.ended(Answer::None, now);
        }
        assert_eq!(at, [0, 0, 0, 1, 2, 3, 4, 5, 6, 7].map(Duration::from_secs));
        // The next song is not held to the last one's ten.
        a.want(Some((song(1, 2), inside(1))), t + 60 * S);
        assert_eq!(a.next(t + 60 * S), start(1, 2, 1));
    }

    #[test]
    fn thirty_at_once_and_then_one_every_two_seconds_whoever_asks() {
        let (mut a, t) = (Asker::default(), Instant::now());
        // A new name on the bus each time, ten a second, for three minutes.
        let mut starts = Vec::new();
        for i in 0..1800u64 {
            let now = t + Duration::from_millis(100 * i);
            a.want(Some((song(i, i), inside(i))), now);
            if let Step::Start(_) = a.next(now) {
                starts.push(now);
                a.ended(Answer::None, now);
            }
            assert!(a.of_players.len() <= 30);
        }
        assert_eq!(starts.len(), 119);
        assert!(starts.windows(61).all(|w| w[60] - w[0] > 60 * S), "sixty in any minute at most");
    }

    /// One player goes through this many songs, one every `each`, each run done at once. The starts,
    /// in seconds since the first song.
    fn skip(a: &mut Asker, t: Instant, songs: u64, each: Duration) -> Vec<f64> {
        let mut starts = Vec::new();
        for i in 0..songs {
            let now = t + each * i as u32;
            a.want(Some((song(1, i), inside(i))), now);
            if let Step::Start(key) = a.next(now) {
                assert_eq!(Step::Start(key), start(1, i, i), "the newest");
                starts.push((now - t).as_secs_f64());
                a.ended(Answer::None, now);
            }
        }
        starts
    }

    #[test]
    fn one_player_has_twenty_places_that_come_back_and_leaves_the_others_theirs() {
        let (mut a, t) = (Asker::default(), Instant::now());
        // A song a second, for two minutes.
        let starts = skip(&mut a, t, 120, S);
        let every_second = (0..29).map(f64::from);
        let every_three = (0..30).map(|i| f64::from(30 + 3 * i));
        assert_eq!(starts, every_second.chain(every_three).collect::<Vec<_>>());
        // Another's is asked for at once, three times.
        let now = t + 119 * S;
        for i in 0..3 {
            a.want(Some((song(2, i), inside(i))), now);
            assert_eq!(a.next(now), start(2, i, i));
            a.ended(Answer::None, now);
        }
    }

    #[test]
    fn the_song_at_which_the_skipping_stops_is_asked_for_within_three_seconds() {
        for each in [100, 500, 1000, 2000].map(Duration::from_millis) {
            for songs in 1..200 {
                let (mut a, t) = (Asker::default(), Instant::now());
                let starts = skip(&mut a, t, songs, each);
                let (last, stop) = (songs - 1, each * (songs - 1) as u32);
                if starts.last() == Some(&stop.as_secs_f64()) {
                    continue;
                }
                let Step::Wait(Some(from)) = a.next(t + stop) else { panic!("song {last}, one every {each:?}, is dropped") };
                assert!(from <= t + stop + 3 * S, "song {last}, one every {each:?}, waits {:?}", from - t - stop);
                assert_eq!(a.next(from), start(1, last, last));
            }
        }
    }

    #[test]
    fn a_song_said_once_more_during_its_run_has_that_one() {
        for answer in [picture("A"), Answer::None] {
            let (mut a, t) = (Asker::default(), Instant::now());
            a.want(Some((song(1, 1), inside(1))), t);
            assert_eq!(a.next(t), start(1, 1, 1));
            // Another number of song, the same identity.
            a.want(Some((Song { track: 2, ..song(1, 1) }, inside(1))), t);
            assert_eq!(a.next(t), IDLE);
            let is_found = answer != Answer::None;
            a.ended(answer, t);
            assert_eq!((pixels(&a).is_some(), a.shown().1, a.next(t + 9 * S)), (is_found, Some(2), IDLE));
        }
    }

    #[test]
    fn eight_pictures_are_kept_and_shown_again_with_no_run() {
        let (mut a, t) = (Asker::default(), Instant::now());
        for i in 1..=9 {
            let now = t + S * i as u32;
            a.want(Some((song(1, i), inside(i))), now);
            assert_eq!(a.next(now), start(1, i, i));
            a.ended(picture(&i.to_string()), now);
        }
        // Played again: another number of song, the same identity.
        let again = |i: u64| Some((Song { track: 100 + i, ..song(1, i) }, inside(i)));
        a.want(again(2), t + 20 * S);
        assert_eq!((pixels(&a).as_deref(), a.next(t + 20 * S)), (Some("2"), IDLE));
        a.want(again(1), t + 20 * S);
        assert_eq!((pixels(&a), a.next(t + 20 * S)), (None, start(1, 1, 1)));
        // The same song and address of another player is another picture.
        a.ended(Answer::None, t + 20 * S);
        a.want(Some((Song { identity: digest(3), ..song(2, 200) }, inside(3))), t + 20 * S);
        assert_eq!((pixels(&a), a.next(t + 20 * S)), (None, start(2, 3, 3)));
        // And of the same one, gone and come back under another number.
        a.ended(Answer::None, t + 20 * S);
        a.want(Some((song(1, 3), inside(3))), t + 20 * S);
        assert_eq!(pixels(&a).as_deref(), Some("3"));
        a.want(Some((Song { player: 9, ..song(1, 3) }, inside(3))), t + 20 * S);
        assert_eq!((pixels(&a), a.next(t + 20 * S)), (None, Step::Start(Key { player: 9, ..key(1, 3, 3) })));
    }

    #[test]
    fn the_words_of_the_protocol() {
        assert_eq!(base64(b""), "");
        assert_eq!((base64(b"h"), base64(b"he"), base64(b"hel")), ("aA==".into(), "aGU=".into(), "aGVs".into()));
        assert_eq!(base64(&[0xfb, 0xff, 0xfe]), "+//+");
        assert_eq!(is_watched(br#"{"watch":["player.artwork"]}"#), Some(true));
        assert_eq!(is_watched(br#"{"watch":[]}"#), Some(false));
        assert_eq!(is_watched(br#"{"write":"player.current","id":1}"#), None);
        assert_eq!(is_watched(b"x"), None);
        let address = |text: &str| Address::of(&Metadata::from([("mpris:artUrl".to_string(), OwnedValue::try_from(Value::from(text.to_string())).unwrap())]));
        assert_eq!(address(""), None);
        assert!(address("FILE:///a").is_some_and(|a| a.is_file));
        assert!(address("data:,a").is_some_and(|a| !a.is_file));
        assert!(address("\u{e9}\u{e9}\u{e9}").is_some_and(|a| !a.is_file));
        assert_eq!(address(&"file:///a".repeat(1000)), None, "too long to be followed");
    }
}
