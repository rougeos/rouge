//! The source `player.artwork`: the picture of the song that `player.current` shows, asked of a
//! program of its own (`kit-artwork`, ../../artwork), which finds it and has it decoded in
//! confinement. This side decides when to ask, and touches no address and no picture's file.
//!
//! The program is started by a socket of the account's service manager, one run a connection. The
//! request is the player's unique name on a line; the answer is `picture` on a line and the
//! pixels, or `none` on a line; no whole answer is `none`.
//!
//! When it is asked (kit/docs/proposals/now-playing-artwork.md, "When a picture is asked for"):
//! at a new song or a new address for the same one, one run at a time, the latest wish waiting; for
//! each player three starts at once and then one a second, ten for one song, and thirty in any
//! minute for all players together. While the song is the same its picture stays until another has
//! come. The last eight pictures are kept, in memory only.
use std::collections::{HashMap, VecDeque};
use std::hash::{BuildHasher, RandomState};
use std::sync::Arc;
use std::time::Duration;

use futures_lite::future;
use kit_artwork::song::Digest;
use serde_json::{Value as Json, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::oneshot;
use tokio::time::Instant;

pub const SOURCE: &str = "player.artwork";

/// The socket, in the account's runtime folder.
const SOCKET: &str = "kit-artwork.sock";
/// The side of the square answered, in pixels, and its length: 4 bytes a pixel.
const SIDE: usize = 128;
const PIXELS: usize = SIDE * SIDE * 4;
const HEAD: &[u8] = b"picture\n";
/// The most a run may take, its end by the service manager in it (6 s).
const RUN_LIMIT: Duration = Duration::from_secs(7);

/// For each player: this many starts at once, then one each EACH.
const AT_ONCE: u32 = 3;
const EACH: Duration = Duration::from_secs(1);
/// The most starts for one song.
const MAX_FOR_SONG: u32 = 10;
/// The most starts in any WINDOW, all players together.
const MAX_IN_WINDOW: usize = 30;
const WINDOW: Duration = Duration::from_secs(60);
/// After an answer of none for a file, which its player may not have written yet: asked again a
/// second after the first answer, and two after the second.
const AGAIN: [Duration; 2] = [Duration::from_secs(1), Duration::from_secs(2)];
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
    pub hash: u64,
    /// `file:`, which may not be there yet.
    pub is_file: bool,
}

impl Address {
    pub fn of(text: &str, hasher: &RandomState) -> Option<Address> {
        let is_file = text.get(..5).is_some_and(|s| s.eq_ignore_ascii_case("file:"));
        (!text.is_empty()).then(|| Address { hash: hasher.hash_one(text), is_file })
    }
}

/// What a picture was asked for by: the player, the song and the address.
type Key = (String, Digest, u64);

/// What to do now.
#[derive(Debug, PartialEq)]
pub enum Step {
    /// Start a run for the player of this unique name.
    Start(String),
    /// End the run there is: its answer is wanted no longer. Its end is still to come.
    Cancel,
    /// Nothing until this moment, if none comes first from outside.
    Wait(Option<Instant>),
}

struct Picture {
    /// A count, to tell two apart.
    number: u64,
    /// Base64, as written to the app.
    pixels: String,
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
    kept: VecDeque<(Key, Arc<Picture>)>,
    count: u64,
    for_song: u32,
    /// Each player's allowance: the moment by which its starts so far are paid for at one a second.
    paid_by: HashMap<String, Instant>,
    /// The starts within WINDOW, the oldest first.
    starts: VecDeque<Instant>,
}

impl Asker {
    /// What is shown now: its song and the address of its picture, or nothing.
    pub fn want(&mut self, shown: Option<(Song, Option<Address>)>, now: Instant) {
        let (song, address) = shown.unzip();
        if song != self.song {
            self.song = song;
            self.address = None;
            self.picture = None;
            self.due = None;
            self.for_song = 0;
        }
        let address = address.flatten();
        if address == self.address {
            return;
        }
        self.address = address;
        self.due = None;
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
        Some((song.owner.clone(), song.identity, self.address?.hash))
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
        let (Some(key), Some((due, asked))) = (key, self.due) else { return Step::Wait(None) };
        if self.for_song >= MAX_FOR_SONG {
            self.due = None;
            return Step::Wait(None);
        }
        self.starts.retain(|at| *at + WINDOW > now);
        self.paid_by.retain(|_, at| *at > now);
        let paid_by = self.paid_by.get(&key.0).copied().unwrap_or(now);
        let mut from = due.max(paid_by.checked_sub(EACH * (AT_ONCE - 1)).unwrap_or(now));
        if self.starts.len() >= MAX_IN_WINDOW {
            from = from.max(self.starts[self.starts.len() - MAX_IN_WINDOW] + WINDOW);
        }
        if from > now {
            return Step::Wait(Some(from));
        }
        self.for_song += 1;
        self.starts.push_back(now);
        self.paid_by.insert(key.0.clone(), paid_by + EACH);
        self.due = None;
        let owner = key.0.clone();
        self.running = Some((key, asked, false));
        Step::Start(owner)
    }

    /// The run ended, with a picture's pixels in base64 or with none.
    pub fn ended(&mut self, pixels: Option<String>, now: Instant) {
        let Some((key, asked, is_canceled)) = self.running.take() else { return };
        if is_canceled || self.key().as_ref() != Some(&key) {
            return;
        }
        match pixels {
            Some(pixels) => {
                self.count += 1;
                let picture = Arc::new(Picture { number: self.count, pixels });
                self.picture = Some(picture.clone());
                self.kept.push_front((key, picture));
                self.kept.truncate(MAX_KEPT);
            }
            None if self.address.is_some_and(|a| a.is_file) => self.due = AGAIN.get(asked).map(|after| (now + *after, asked + 1)),
            None => {}
        }
    }

    /// What tells two lines apart, and is cheap to compare: the song and its picture's number.
    pub fn shown(&self) -> (Option<u64>, Option<u64>) {
        (self.song.as_ref().map(|s| s.track), self.picture.as_ref().map(|p| p.number))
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

/// One run: the pixels in base64, or `None`. `cancel` sent, or dropped, asks the program to end; it
/// is waited for, so that there is never a second one beside it.
pub async fn run(owner: String, cancel: oneshot::Receiver<()>) -> Option<String> {
    tokio::time::timeout(RUN_LIMIT, exchange(owner, cancel)).await.ok().flatten()
}

async fn exchange(owner: String, cancel: oneshot::Receiver<()>) -> Option<String> {
    let path = std::path::Path::new(&std::env::var_os("XDG_RUNTIME_DIR")?).join(SOCKET);
    let mut connection = UnixStream::connect(path).await.ok()?;
    connection.write_all(format!("{owner}\n").as_bytes()).await.ok()?;
    let mut answer = Vec::new();
    // One byte more than an answer is taken: there must be none.
    let read = async { (&mut connection).take((HEAD.len() + PIXELS + 1) as u64).read_to_end(&mut answer).await.is_ok() };
    let canceled = async {
        let _ = cancel.await;
        false
    };
    if !future::or(read, canceled).await {
        // The program ends at this; its end closes the connection.
        connection.shutdown().await.ok()?;
        let mut rest = [0; 4096];
        while connection.read(&mut rest).await.is_ok_and(|n| n > 0) {}
        return None;
    }
    answer.strip_prefix(HEAD).filter(|pixels| pixels.len() == PIXELS).map(base64)
}

fn base64(bytes: &[u8]) -> String {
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

    fn digest(n: u64) -> Digest {
        Digest::of(&n.to_string())
    }

    fn song(player: u64, track: u64) -> Song {
        Song { owner: format!(":1.{player}"), player, track, identity: digest(track) }
    }

    fn file(hash: u64) -> Option<Address> {
        Some(Address { hash, is_file: true })
    }

    fn inside(hash: u64) -> Option<Address> {
        Some(Address { hash, is_file: false })
    }

    fn start(player: u64) -> Step {
        Step::Start(format!(":1.{player}"))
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
        assert_eq!((a.next(t), a.next(t)), (start(1), IDLE));
        a.ended(Some("A".into()), t);
        assert_eq!((pixels(&a).as_deref(), a.next(t + 9 * S)), (Some("A"), IDLE));
        // Again the same, then another address that gives nothing, then none at all.
        a.want(Some((song(1, 1), inside(5))), t);
        assert_eq!(a.next(t), IDLE);
        a.want(Some((song(1, 1), inside(6))), t);
        assert_eq!(a.next(t), start(1));
        assert_eq!(pixels(&a).as_deref(), Some("A"), "it stays while another is found");
        a.ended(None, t);
        a.want(Some((song(1, 1), None)), t);
        assert_eq!((pixels(&a).as_deref(), a.next(t + 9 * S)), (Some("A"), IDLE));
        // A new song has none of it.
        a.want(Some((song(1, 2), None)), t);
        assert_eq!((pixels(&a), a.shown()), (None, (Some(2), None)));
    }

    #[test]
    fn a_newer_wish_cancels_and_the_latest_is_served() {
        let (mut a, t) = (Asker::default(), Instant::now());
        a.want(Some((song(1, 1), inside(1))), t);
        assert_eq!(a.next(t), start(1));
        a.want(Some((song(1, 2), inside(2))), t);
        assert_eq!((a.next(t), a.next(t)), (Step::Cancel, IDLE));
        a.want(Some((song(1, 3), inside(3))), t);
        assert_eq!(a.next(t), IDLE, "the one canceled has not ended");
        a.ended(Some("1".into()), t);
        assert_eq!((pixels(&a), a.next(t)), (None, start(1)));
        a.ended(Some("3".into()), t);
        assert_eq!(pixels(&a).as_deref(), Some("3"));
        // Away and back during a run: the canceled answer is not taken, and it is asked again.
        a.want(Some((song(1, 4), inside(4))), t + 9 * S);
        assert_eq!(a.next(t + 9 * S), start(1));
        a.want(Some((song(1, 5), inside(5))), t + 9 * S);
        assert_eq!(a.next(t + 9 * S), Step::Cancel);
        a.want(Some((song(1, 4), inside(4))), t + 9 * S);
        a.ended(Some("4".into()), t + 9 * S);
        assert_eq!((pixels(&a), a.next(t + 9 * S)), (None, start(1)));
        // Nothing shown, or nobody watching.
        a.want(None, t + 9 * S);
        assert_eq!((a.next(t + 9 * S), a.shown()), (Step::Cancel, (None, None)));
    }

    #[test]
    fn a_file_not_there_is_asked_twice_more() {
        let (mut a, t) = (Asker::default(), Instant::now());
        a.want(Some((song(1, 1), file(1))), t);
        assert_eq!(a.next(t), start(1));
        a.ended(None, t);
        assert_eq!(a.next(t), Step::Wait(Some(t + S)));
        assert_eq!(a.next(t + S), start(1));
        a.ended(None, t + S);
        assert_eq!(a.next(t + S), Step::Wait(Some(t + 3 * S)));
        assert_eq!(a.next(t + 3 * S), start(1));
        a.ended(None, t + 3 * S);
        assert_eq!(a.next(t + 60 * S), IDLE);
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
            a.ended(None, now);
        }
        assert_eq!(at, [0, 0, 0, 1, 2, 3, 4, 5, 6, 7].map(Duration::from_secs));
        // The next song is not held to the last one's ten.
        a.want(Some((song(1, 2), inside(1))), t + 60 * S);
        assert_eq!(a.next(t + 60 * S), start(1));
    }

    #[test]
    fn thirty_in_any_minute_whoever_asks() {
        let (mut a, t) = (Asker::default(), Instant::now());
        // A new name on the bus each time, ten a second.
        let mut starts = Vec::new();
        for i in 0..1800u64 {
            let now = t + Duration::from_millis(100 * i);
            a.want(Some((song(i, i), inside(i))), now);
            if let Step::Start(_) = a.next(now) {
                starts.push(now);
                a.ended(None, now);
            }
        }
        assert_eq!(starts.len(), 90, "three minutes");
        assert!(starts.windows(31).all(|w| w[30] - w[0] >= WINDOW));
        assert!(a.paid_by.len() <= 30 && a.starts.len() <= 30);
    }

    #[test]
    fn eight_pictures_are_kept_and_shown_again_with_no_run() {
        let (mut a, t) = (Asker::default(), Instant::now());
        for i in 1..=9 {
            let now = t + S * i as u32;
            a.want(Some((song(1, i), inside(i))), now);
            assert_eq!(a.next(now), start(1));
            a.ended(Some(i.to_string()), now);
        }
        // Played again: another number of song, the same identity.
        let again = |i: u64| Some((Song { track: 100 + i, ..song(1, i) }, inside(i)));
        a.want(again(2), t + 20 * S);
        assert_eq!((pixels(&a).as_deref(), a.next(t + 20 * S)), (Some("2"), IDLE));
        a.want(again(1), t + 20 * S);
        assert_eq!((pixels(&a), a.next(t + 20 * S)), (None, start(1)));
        // The same song and address of another player is another picture.
        a.ended(None, t + 20 * S);
        a.want(Some((Song { identity: digest(3), ..song(2, 200) }, inside(3))), t + 20 * S);
        assert_eq!((pixels(&a), a.next(t + 20 * S)), (None, start(2)));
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
        let hasher = RandomState::new();
        assert_eq!(Address::of("", &hasher), None);
        assert!(Address::of("FILE:///a", &hasher).is_some_and(|a| a.is_file));
        assert!(Address::of("data:,a", &hasher).is_some_and(|a| !a.is_file));
        assert!(Address::of("\u{e9}\u{e9}\u{e9}", &hasher).is_some_and(|a| !a.is_file));
    }
}
