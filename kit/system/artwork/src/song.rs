//! What a request is for: a song and the address of its picture, each as a number made here for both
//! sides. The player helper asks by what it read of the player; the program reads the player again,
//! later, and by then it may say something else. The two numbers tell, so a picture is only ever
//! that of the song it was asked for.
use std::collections::HashMap;
use std::fmt;

use zbus::zvariant::{OwnedValue, Value};

use crate::address;

/// What a player says is playing, as it sent it (the interface's `Metadata`).
pub type Metadata = HashMap<String, OwnedValue>;

/// The most of a text that is told apart, in bytes, and of a list, in texts: far past any line shown.
/// Past them the length alone counts, so that a player which sends megabytes costs no more than that.
const MAX_PART: usize = 4096;
const MAX_LIST: usize = 64;

/// A number for a text of any length, the same in every process and every build: 128-bit FNV-1a.
/// Two texts by chance are never the same number. A player could make two that are, and would gain
/// nothing: it names its songs and their pictures as it likes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Digest(u128);

impl Digest {
    const START: Digest = Digest(0x6c62272e07bb014262b821756295c58d);
    const PRIME: u128 = 0x0000000001000000000000000000013B;

    pub fn of(text: &str) -> Digest {
        Digest::START.part(b's', text.as_bytes())
    }

    fn with(self, bytes: &[u8]) -> Digest {
        Digest(bytes.iter().fold(self.0, |d, b| (d ^ u128::from(*b)).wrapping_mul(Self::PRIME)))
    }

    /// A part among others: its kind and its length first, so that no two lists of parts are the
    /// same bytes.
    fn part(self, kind: u8, bytes: &[u8]) -> Digest {
        self.with(&[kind]).with(&(bytes.len() as u64).to_le_bytes()).with(bytes)
    }

    fn text(self, text: &str) -> Digest {
        let bytes = text.as_bytes();
        self.with(b"s").with(&(bytes.len() as u64).to_le_bytes()).with(&bytes[..bytes.len().min(MAX_PART)])
    }

    fn value(self, v: &Value) -> Digest {
        match v {
            Value::Str(s) => self.text(s.as_str()),
            Value::ObjectPath(o) => self.text(o.as_str()),
            Value::Array(a) => a.iter().take(MAX_LIST).fold(self.part(b'a', &(a.len() as u64).to_le_bytes()), |d, v| d.value(v)),
            Value::Value(inner) => self.value(inner),
            // Neither a text nor a list: only that it is there.
            _ => self.part(b'?', b""),
        }
    }
}

/// The song: its id, title, artists, album and address, each as the player sent it, before any is cut
/// to be shown. The last two tell apart files with no title, of a player that gives one id to all. Its
/// length is left out: one that comes later is the same song's.
pub fn song(metadata: &Metadata) -> Digest {
    ["mpris:trackid", "xesam:title", "xesam:artist", "xesam:album", "xesam:url"].iter().fold(Digest::START, |d, key| match metadata.get(*key) {
        Some(v) => d.value(v),
        None => d.part(b'-', b""),
    })
}

/// The address of the song's picture, if it names one, and one no longer than is ever followed.
pub fn address(metadata: &Metadata) -> Option<&str> {
    match &**metadata.get("mpris:artUrl")? {
        Value::Str(text) => Some(text.as_str()).filter(|t| !t.is_empty() && !address::is_too_long(t)),
        _ => None,
    }
}

/// What a request is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Wanted {
    pub song: Digest,
    pub address: Digest,
}

impl Wanted {
    /// The song of `metadata`, and `address`, its picture's.
    pub fn of(metadata: &Metadata, address: &str) -> Wanted {
        Wanted { song: song(metadata), address: Digest::of(address) }
    }

    pub fn parse(text: &str) -> Option<Wanted> {
        if text.len() != 64 || !text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return None;
        }
        let digest = |part: &str| u128::from_str_radix(part, 16).ok().map(Digest);
        Some(Wanted { song: digest(&text[..32])?, address: digest(&text[32..])? })
    }
}

/// As a request has it: 64 hexadecimal digits.
impl fmt::Display for Wanted {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:032x}{:032x}", self.song.0, self.address.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::zvariant::ObjectPath;

    fn metadata(entries: &[(&str, Value<'static>)]) -> Metadata {
        entries.iter().map(|(k, v)| (k.to_string(), OwnedValue::try_from(v.try_clone().unwrap()).unwrap())).collect()
    }

    #[test]
    fn a_digest_is_the_published_one() {
        // So that another build, or another program, makes the same.
        assert_eq!(Digest::START.with(b"a"), Digest(0xd228cb696f1a8caf78912b704e4a8964));
    }

    #[test]
    fn a_song_is_all_that_is_said_of_it() {
        let long = "x".repeat(300);
        let songs = [
            metadata(&[]),
            metadata(&[("xesam:title", Value::from("A"))]),
            metadata(&[("xesam:title", Value::from("A "))]),
            metadata(&[("xesam:artist", Value::from("A"))]),
            metadata(&[("xesam:artist", Value::from(vec!["A".to_string()]))]),
            metadata(&[("xesam:artist", Value::from(vec!["A".to_string(), "B".to_string()]))]),
            metadata(&[("xesam:artist", Value::from(vec!["AB".to_string()]))]),
            metadata(&[("xesam:title", Value::from("A")), ("mpris:trackid", Value::from(ObjectPath::try_from("/a/1").unwrap()))]),
            metadata(&[("xesam:title", Value::from("A")), ("mpris:trackid", Value::from(ObjectPath::try_from("/a/2").unwrap()))]),
            // The same for longer than any line shows.
            metadata(&[("xesam:title", Value::from(format!("{long}1")))]),
            metadata(&[("xesam:title", Value::from(format!("{long}2")))]),
            // No title, and one id for every song.
            metadata(&[("xesam:album", Value::from("A"))]),
            metadata(&[("xesam:url", Value::from("file:///a/1"))]),
            metadata(&[("xesam:url", Value::from("file:///a/2"))]),
        ];
        for (i, a) in songs.iter().enumerate() {
            for (j, b) in songs.iter().enumerate() {
                assert_eq!(song(a) == song(b), i == j, "{i} {j}");
            }
        }
        // Its length and its picture are not what it is.
        let more = metadata(&[("xesam:title", Value::from("A")), ("mpris:length", Value::from(5i64)), ("mpris:artUrl", Value::from("data:,a"))]);
        assert_eq!(song(&more), song(&songs[1]));
    }

    #[test]
    fn so_much_of_a_text_and_of_a_list_is_told_apart() {
        let title = |end: &str| song(&metadata(&[("xesam:title", Value::from(format!("{}{end}", "x".repeat(MAX_PART - 1))))]));
        assert_ne!(title("1"), title("2"));
        assert_eq!(title("x1"), title("x2"));
        assert_ne!(title("x"), title("xx"), "its length");
        let artists = |end: &[&str]| {
            let list: Vec<String> = std::iter::repeat_n("x", MAX_LIST - 1).chain(end.iter().copied()).map(str::to_string).collect();
            song(&metadata(&[("xesam:artist", Value::from(list))]))
        };
        assert_ne!(artists(&["1"]), artists(&["2"]));
        assert_eq!(artists(&["x", "1"]), artists(&["x", "2"]));
        assert_ne!(artists(&["x"]), artists(&["x", "x"]), "its length");
        // An address is told apart whole: it can be the picture itself.
        assert_ne!(Digest::of(&format!("{}1", "x".repeat(MAX_PART))), Digest::of(&format!("{}2", "x".repeat(MAX_PART))));
    }

    #[test]
    fn what_is_wanted_is_written_and_read() {
        let one = metadata(&[("xesam:title", Value::from("A"))]);
        let wanted = Wanted::of(&one, "data:,a");
        assert_ne!(wanted, Wanted::of(&one, "data:,b"));
        assert_ne!(wanted, Wanted::of(&metadata(&[]), "data:,a"));
        let text = wanted.to_string();
        assert_eq!((text.len(), Wanted::parse(&text)), (64, Some(wanted)));
        let small = Wanted { song: Digest(1), address: Digest(0) };
        assert_eq!(Wanted::parse(&small.to_string()), Some(small));
        for bad in ["", &text[1..], &format!("{text}0"), &text.to_uppercase(), &format!("+{}", &text[1..]), &"\u{e9}".repeat(32)] {
            assert_eq!(Wanted::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn an_address_too_long_is_none() {
        let named = |text: String| address(&metadata(&[("mpris:artUrl", Value::from(text))])).map(str::len);
        assert_eq!(address(&metadata(&[])), None);
        assert_eq!(address(&metadata(&[("mpris:artUrl", Value::from(5u32))])), None);
        assert_eq!(named(String::new()), None);
        assert_eq!(named(format!("file:///{}", "a".repeat(4088))), Some(4096));
        assert_eq!(named(format!("file:///{}", "a".repeat(4089))), None);
        // The largest picture followed inside an address, and one no picture followed is as long as.
        assert!(named(format!("data:image/png;base64,{}", "A".repeat((1usize << 20).div_ceil(3) * 4))).is_some());
        assert_eq!(named(format!("data:image/png;base64,{}", "A".repeat(2 << 20))), None);
    }
}
