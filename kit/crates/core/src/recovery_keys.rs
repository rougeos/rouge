//! The recovery keys that the framework draws itself (D248, T1984). A service that makes one says it in
//! the answer to a call that took a password ([`crate::password_calls`]); that answer is read here, the key
//! is kept here and drawn from here, and the app has a number for it. It is wiped as soon as the app lets it
//! go ([`forget`]).
//!
//! What this cannot keep in: a screen reader is told the key, letter by letter, so it is on the
//! accessibility bus while it shows; a picture of the screen has it; the renderer's text layout keeps
//! copies of what it shaped; and a window that another covers counts as drawn.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::io::Read;
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::{Mutex, MutexGuard};

use serde::Deserialize;
use serde::de::{Deserializer, IgnoredAny, MapAccess, Visitor};
use zeroize::Zeroizing;

/// The longest answer to such a call. It is read into one block that never grows, so no copy of a key is
/// left behind by growing it.
const MAX_ANSWER_BYTES: usize = 16384;

/// The description of an element that draws a key: nothing that a screen reader says, and what tells the
/// inspect interface which element to leave out, whether the key is still held or not.
pub const MARK: &str = "\u{2063}";

struct Key {
    text: Zeroizing<String>,
    is_drawn: bool,
}

/// One lock for both: whether a call is still waited for and the key of its answer is kept are one step.
/// Numbers never start again, whatever of the app is loaded anew.
struct Keys {
    held: BTreeMap<u32, Key>,
    /// The calls that are still waited for, each with its connection once that is being read, to cut it by.
    waits: BTreeMap<u32, Option<UnixStream>>,
    last_key: u32,
    last_wait: u32,
}

static KEYS: Mutex<Keys> = Mutex::new(Keys { held: BTreeMap::new(), waits: BTreeMap::new(), last_key: 0, last_wait: 0 });

fn keys() -> MutexGuard<'static, Keys> {
    KEYS.lock().unwrap_or_else(|e| e.into_inner())
}

/// A number for a call that is about to be made, until [`end`].
pub fn new_wait() -> u32 {
    let mut keys = keys();
    keys.last_wait += 1;
    let n = keys.last_wait;
    keys.waits.insert(n, None);
    n
}

fn cut(connection: UnixStream) {
    let _ = connection.shutdown(Shutdown::Both);
}

/// Nobody waits for call `wait` any more: its connection is ended, and a key in its answer is not kept.
pub fn cancel(wait: u32) {
    if let Some(connection) = keys().waits.remove(&wait).flatten() {
        cut(connection);
    }
}

/// Call `wait` is over.
pub fn end(wait: u32) {
    keys().waits.remove(&wait);
}

/// Wipes key `n`.
pub fn forget(n: u32) {
    keys().held.remove(&n);
}

/// Wipes every key and cuts every read: the app's program is another than the one that asked for them.
pub fn forget_all() {
    let mut keys = keys();
    keys.held.clear();
    std::mem::take(&mut keys.waits).into_values().flatten().for_each(cut);
}

/// Key `n` for a frame that is being built. None: it is wiped.
pub fn text(n: u32) -> Option<Zeroizing<String>> {
    keys().held.get(&n).map(|key| key.text.clone())
}

/// A frame has been drawn with all of an element that shows `shown` inside what clips it. Asked by what
/// the frame showed: an element may have been given another key since.
pub fn drawn(shown: &str) {
    keys().held.values_mut().filter(|key| *key.text == shown).for_each(|key| key.is_drawn = true);
}

/// Whether a key is held that no frame has had yet.
pub fn any_undrawn() -> bool {
    keys().held.values().any(|key| !key.is_drawn)
}

/// Whether a frame has been drawn with key `n`: until then nobody can have read it.
pub fn is_drawn(n: u32) -> bool {
    keys().held.get(&n).is_some_and(|key| key.is_drawn)
}

/// A key as a screen reader is to say it: letter by letter, with a pause between its groups.
pub fn spelled(text: &str) -> Zeroizing<String> {
    let mut said = Zeroizing::new(String::with_capacity(text.len() * 2 + 8));
    for c in text.chars() {
        if c == '-' {
            said.push(',');
        } else {
            if !said.is_empty() {
                said.push(' ');
            }
            said.push(c);
        }
    }
    said
}

/// Whether `text` has a held key in it, as written or as spelled. For what is told of a window to a
/// program that looks at it (`inspect`).
pub fn is_in(text: &str) -> bool {
    keys().held.values().any(|key| text.contains(&*key.text) || text.contains(&*spelled(&key.text)))
}

/// What a call's answer may be, by the same rules as the app's own reader has (`isAnswer` of
/// `@rouge-kit/system`): `error` is a text or not there, `continues` a truth or not there, `parameters` an
/// object, null or not there. The key is borrowed from the block: a key is letters and dashes, so nothing
/// of it is escaped, and an answer in which something is does not parse.
#[derive(Deserialize)]
struct Answer<'a> {
    #[serde(borrow)]
    parameters: Option<Parameters<'a>>,
    #[serde(default, borrow, deserialize_with = "present")]
    error: Option<Cow<'a, str>>,
    #[serde(default, deserialize_with = "present")]
    continues: Option<bool>,
}

/// A member that is there has a value of its kind: null is none.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(from: D) -> Result<Option<T>, D::Error> {
    T::deserialize(from).map(Some)
}

/// An object's `recovery_key`. Read as a map, so that a list is not taken for one.
struct Parameters<'a>(Option<&'a str>);

impl<'de: 'a, 'a> Deserialize<'de> for Parameters<'a> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Members;
        impl<'de> Visitor<'de> for Members {
            type Value = Parameters<'de>;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut key = None;
                while let Some(name) = map.next_key::<Cow<str>>()? {
                    if name == "recovery_key" {
                        key = Some(map.next_value()?);
                    } else {
                        map.next_value::<IgnoredAny>()?;
                    }
                }
                Ok(Parameters(key))
            }
        }
        from.deserialize_map(Members)
    }
}

/// How the answer with a stored key begins, as `answer_for_app` writes it.
const KEPT: &str = r#"{"parameters":{"recovery_key":"#;

/// Reads the one answer of the call `wait`, which makes a key, to its zero byte, and gives what the app may
/// have of it: an error's name and parameters, or the key's number in the key's place. Empty: it was not
/// read whole, is not understood, has a key where none belongs, or nobody waits for it; the app cannot know
/// what was done.
///
/// The connection comes back only with a stored key, to say `Confirm` on. Every other end closes it here:
/// an answer with a key may still lie unread in it.
pub fn read_answer(mut from: UnixStream, wait: u32) -> (String, Option<UnixStream>) {
    let answer = read_one(&mut from, wait);
    if answer.starts_with(KEPT) {
        return (answer, Some(from));
    }
    let _ = from.shutdown(Shutdown::Both);
    (answer, None)
}

fn read_one(from: &mut UnixStream, wait: u32) -> String {
    // A read that nothing could end is not begun.
    let Ok(ours) = from.try_clone() else { return String::new() };
    match keys().waits.get_mut(&wait) {
        Some(waiting) => *waiting = Some(ours),
        None => return String::new(),
    }
    // The connection is made so that nothing waits on it, and the answer is waited for here.
    if from.set_nonblocking(false).is_err() {
        return String::new();
    }
    let mut block = Zeroizing::new(vec![0; MAX_ANSWER_BYTES]);
    let answer = read_whole(from, &mut block).map_or_else(String::new, |answer| answer_for_app(answer, wait));
    let _ = from.set_nonblocking(true);
    answer
}

fn read_whole<'a>(from: &mut UnixStream, block: &'a mut [u8]) -> Option<&'a [u8]> {
    let mut length = 0;
    while length < block.len() {
        match from.read(&mut block[length..]) {
            Ok(0) => return None,
            Ok(n) => {
                if let Some(zero) = block[length..length + n].iter().position(|&b| b == 0) {
                    return Some(&block[..length + zero]);
                }
                length += n;
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    None
}

fn answer_for_app(answer: &[u8], wait: u32) -> String {
    let Ok(text) = std::str::from_utf8(answer) else { return String::new() };
    if !text.trim_start().starts_with('{') {
        return String::new();
    }
    let Ok(parsed) = serde_json::from_str::<Answer>(text) else { return String::new() };
    match (parsed.error, parsed.parameters.and_then(|p| p.0)) {
        (Some(error), _) => error_for_app(&error, text),
        (None, Some(key)) if parsed.continues != Some(true) && !key.is_empty() => {
            let mut keys = keys();
            // Given up or loaded anew since it was read: the key is wiped with the block.
            if !keys.waits.contains_key(&wait) {
                return String::new();
            }
            keys.last_key += 1;
            let n = keys.last_key;
            keys.held.insert(n, Key { text: Zeroizing::new(key.to_owned()), is_drawn: false });
            format!("{KEPT}{n}}}}}")
        }
        _ => String::new(),
    }
}

/// An error, written again from its name and parameters and nothing beside them. One that has a member
/// with the key's name, wherever and however it is written, is not handed on.
fn error_for_app(error: &str, text: &str) -> String {
    fn has_key(v: &serde_json::Value) -> bool {
        match v {
            serde_json::Value::Object(members) => members.iter().any(|(name, v)| name == "recovery_key" || has_key(v)),
            serde_json::Value::Array(items) => items.iter().any(has_key),
            _ => false,
        }
    }
    let Ok(mut whole) = serde_json::from_str::<serde_json::Value>(text) else { return String::new() };
    let parameters = whole.get_mut("parameters").map(serde_json::Value::take).unwrap_or_default();
    if has_key(&parameters) {
        return String::new();
    }
    serde_json::json!({ "error": error, "parameters": parameters }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const KEY: &str = "cbdefghi-jklnrtuv";

    /// The store is the process's: one test at a time.
    fn alone() -> MutexGuard<'static, ()> {
        static ALONE: Mutex<()> = Mutex::new(());
        let alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
        forget_all();
        alone
    }

    fn whole() -> String {
        format!(r#"{{"parameters":{{"recovery_key":"{KEY}"}}}}"#)
    }

    fn read(parts: &[&[u8]]) -> String {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        for part in parts {
            theirs.write_all(part).unwrap();
        }
        drop(theirs);
        let wait = new_wait();
        let (answer, connection) = read_answer(ours, wait);
        assert_eq!(connection.is_some(), answer.starts_with(KEPT), "{answer}");
        end(wait);
        answer
    }

    fn number_of(answer: &str) -> u32 {
        answer.strip_prefix(r#"{"parameters":{"recovery_key":"#).unwrap().strip_suffix("}}").unwrap().parse().unwrap()
    }

    #[test]
    fn the_answer_has_a_number_in_the_keys_place() {
        let _alone = alone();
        let answer = read(&[br#"{"parameters":{"recovery_key":"cbdefghi-"#, b"jklnrtuv\"}}\0"]);
        assert!(!answer.contains("cbde"), "{answer}");
        let n = number_of(&answer);
        assert_eq!(text(n).unwrap().as_str(), KEY);
        forget(n);
        assert!(text(n).is_none() && !is_drawn(n));
    }

    /// The app's reader is held to the same lines (packages/system/test/accountsService.test.mjs).
    #[test]
    fn answers_are_read_as_the_apps_own_reader_reads_them() {
        let _alone = alone();
        for line in include_str!("../../../packages/system/test/key-answers.jsonl").lines() {
            let line: serde_json::Value = serde_json::from_str(line).unwrap();
            let answer = line["answer"].as_str().unwrap();
            let told = read(&[answer.as_bytes(), b"\0"]);
            let is = match serde_json::from_str::<serde_json::Value>(&told) {
                Err(_) => "none",
                Ok(v) if v.get("error").is_some() => "error",
                Ok(_) => "key",
            };
            assert_eq!(is, line["is"].as_str().unwrap(), "{answer}");
        }
    }

    #[test]
    fn an_error_is_written_again_from_its_parts_and_never_with_a_key() {
        let _alone = alone();
        let told = read(&[br#"{"error":"a.B","parameters":{"reason":"wrong","seconds":0},"more":{"recovery_key":"cbde"}}"#, b"\0"]);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&told).unwrap(), serde_json::json!({ "error": "a.B", "parameters": { "reason": "wrong", "seconds": 0 } }), "{told}");
        for none in [r#"{"error":"a.B","parameters":{"recovery_key":"cbde"}}"#, r#"{"error":"a.B","parameters":{"of":[{"recovery\u005fkey":"cbde"}]}}"#] {
            assert_eq!(read(&[none.as_bytes(), b"\0"]), "", "{none}");
        }
        assert!(!any_undrawn(), "none of them is held");
    }

    #[test]
    fn what_is_not_one_whole_answer_is_nothing() {
        let _alone = alone();
        for none in ["".to_owned(), whole(), format!("{}{}\0", " ".repeat(MAX_ANSWER_BYTES), whole())] {
            assert_eq!(read(&[none.as_bytes()]), "", "{:.80}", none);
        }
    }

    #[test]
    fn a_connection_with_no_key_of_its_own_is_ended_here() {
        let _alone = alone();
        let long = format!("{}{}", " ".repeat(MAX_ANSWER_BYTES), whole());
        for (how, answer, is_given_up) in [
            ("a refusal", r#"{"error":"a.B","parameters":{}}"#, false),
            ("more to come", r#"{"continues":true,"parameters":{"recovery_key":"cbde"}}"#, false),
            ("too long", long.as_str(), false),
            ("given up", r#"{"parameters":{"recovery_key":"cbde"}}"#, true),
        ] {
            let (ours, mut theirs) = UnixStream::pair().unwrap();
            // Held open past the call's end, as the store's own copy is until then: only an end of the
            // connection itself ends it.
            let _still_open = ours.try_clone().unwrap();
            let answer = format!("{answer}\0");
            let writing = std::thread::spawn(move || {
                let _ = theirs.write_all(answer.as_bytes());
                theirs
            });
            let wait = new_wait();
            if is_given_up {
                cancel(wait);
            }
            let connection = read_answer(ours, wait).1;
            end(wait);
            assert!(connection.is_none(), "{how}: the connection is not handed on");
            let mut theirs = writing.join().unwrap();
            theirs.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
            assert_eq!(theirs.read(&mut [0]).unwrap(), 0, "{how}: and is ended");
        }
    }

    #[test]
    fn it_waits_on_a_connection_that_was_made_not_to() {
        let _alone = alone();
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        ours.set_nonblocking(true).unwrap();
        let later = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            theirs.write_all(b"{\"parameters\":{\"recovery_key\":\"cbde\"}}\0").unwrap();
            theirs
        });
        let (answer, connection) = read_answer(ours, new_wait());
        assert!(answer.starts_with(KEPT), "{answer}");
        // And it is handed on as it came.
        assert_eq!(std::io::Read::read(&mut connection.unwrap(), &mut [0]).unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
        drop(later.join().unwrap());
    }

    #[test]
    fn a_call_that_is_given_up_or_cut_keeps_no_key() {
        let _alone = alone();
        let answer = format!("{}\0", whole());
        for (how, give_up) in [("given up", cancel as fn(u32)), ("loaded anew", |_| forget_all())] {
            // Before the read, and between the answer's coming and its being read.
            let (ours, mut theirs) = UnixStream::pair().unwrap();
            theirs.write_all(answer.as_bytes()).unwrap();
            let wait = new_wait();
            give_up(wait);
            assert_eq!(read_answer(ours, wait).0, "", "{how}, before");
            let wait = new_wait();
            give_up(wait);
            assert_eq!(answer_for_app(&answer.as_bytes()[..answer.len() - 1], wait), "", "{how}, late");
            assert!(!any_undrawn(), "{how}");
        }
        // One that waits is ended.
        let (ours, _theirs) = UnixStream::pair().unwrap();
        let wait = new_wait();
        let reading = std::thread::spawn(move || read_answer(ours, wait).0);
        std::thread::sleep(std::time::Duration::from_millis(50));
        forget_all();
        assert_eq!(reading.join().unwrap(), "");
    }

    #[test]
    fn a_number_is_given_once() {
        let _alone = alone();
        let first = new_wait();
        forget_all();
        assert!(new_wait() > first);
    }

    #[test]
    fn a_key_is_drawn_once_it_is_said_to_be() {
        let _alone = alone();
        let n = number_of(&read(&[whole().as_bytes(), b"\0"]));
        assert!(any_undrawn() && !is_drawn(n));
        drawn("cbdefghi");
        assert!(!is_drawn(n), "a part of it is not it");
        drawn(KEY);
        assert!(!any_undrawn() && is_drawn(n));
    }

    #[test]
    fn it_is_found_as_written_and_as_spelled_until_it_is_wiped() {
        let _alone = alone();
        assert_eq!(spelled(KEY).as_str(), "c b d e f g h i, j k l n r t u v");
        let n = number_of(&read(&[whole().as_bytes(), b"\0"]));
        assert!(is_in(&format!("Your key: {KEY}.")) && is_in(&spelled(KEY)) && !is_in("cbdefghi"));
        forget(n);
        assert!(!is_in(KEY));
    }
}
