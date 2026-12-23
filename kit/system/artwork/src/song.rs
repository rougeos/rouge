//! What a song is, as a number made here for both sides of a request: the player helper, which
//! asks for a picture, and the program, which reads the player again to find it.
use std::collections::HashMap;

use zbus::zvariant::{OwnedValue, Value};

/// What a player says is playing, as it sent it (the interface's `Metadata`).
pub type Metadata = HashMap<String, OwnedValue>;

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

    fn value(self, v: &Value) -> Digest {
        match v {
            Value::Str(s) => self.part(b's', s.as_str().as_bytes()),
            Value::ObjectPath(o) => self.part(b's', o.as_str().as_bytes()),
            Value::Array(a) => a.iter().fold(self.part(b'a', &(a.len() as u64).to_le_bytes()), |d, v| d.value(v)),
            Value::Value(inner) => self.value(inner),
            // No id, title or artist: only that it is there.
            _ => self.part(b'?', b""),
        }
    }
}

/// The song: its id, title and artists, the whole of each as the player sent it, before any is cut
/// to be shown. Its length is left out: one that comes later is the same song's.
pub fn song(metadata: &Metadata) -> Digest {
    ["mpris:trackid", "xesam:title", "xesam:artist"].iter().fold(Digest::START, |d, key| match metadata.get(*key) {
        Some(v) => d.value(v),
        None => d.part(b'-', b""),
    })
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
}
