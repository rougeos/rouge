//! The recovery keys that the framework draws itself (D248, T1984). A service that makes one says it in
//! the answer to a call that took a password ([`crate::password_calls`]); that answer is read here, the key
//! is kept here and drawn from here, and the app has a number for it. It is wiped as soon as the app lets it
//! go ([`forget`]).
//!
//! What this cannot keep in: a screen reader is told the key, letter by letter, so it is on the
//! accessibility bus while it shows; a picture of the screen has it; and the renderer's text layout keeps
//! copies of what it shaped.

use std::collections::BTreeMap;
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::sync::{Mutex, MutexGuard};

use serde::Deserialize;
use serde::de::IgnoredAny;
use zeroize::Zeroizing;

/// The longest answer to such a call. It is read into one block that never grows, so no copy of a key is
/// left behind by growing it.
const MAX_ANSWER_BYTES: usize = 16384;

struct Key {
    text: Zeroizing<String>,
    /// The surface that has built it into a frame which is not drawn yet.
    built_on: Option<u32>,
    is_drawn: bool,
}

#[derive(Default)]
struct Keys {
    held: BTreeMap<u32, Key>,
    last: u32,
}

static KEYS: Mutex<Option<Keys>> = Mutex::new(None);

fn keys() -> MutexGuard<'static, Option<Keys>> {
    KEYS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Keeps `text`, and gives the number for it.
pub fn hold(text: &str) -> u32 {
    let mut keys = keys();
    let keys = keys.get_or_insert_default();
    keys.last += 1;
    keys.held.insert(keys.last, Key { text: Zeroizing::new(text.to_owned()), built_on: None, is_drawn: false });
    keys.last
}

/// Wipes key `n`. Whether it was held.
pub fn forget(n: u32) -> bool {
    keys().as_mut().is_some_and(|keys| keys.held.remove(&n).is_some())
}

/// Wipes every key: the app's program is another than the one that asked for them.
pub fn forget_all() {
    if let Some(keys) = keys().as_mut() {
        keys.held.clear();
    }
}

/// Key `n` for a frame that surface `surface` is building. None: it is wiped.
pub fn build(n: u32, surface: u32) -> Option<Zeroizing<String>> {
    let mut keys = keys();
    let key = keys.as_mut()?.held.get_mut(&n)?;
    key.built_on = Some(surface);
    Some(key.text.clone())
}

/// Surface `surface` has drawn a frame: the keys that it built are on screen.
pub fn frame_drawn(surface: u32) {
    for key in keys().iter_mut().flat_map(|keys| keys.held.values_mut()) {
        if key.built_on == Some(surface) {
            key.is_drawn = true;
        }
    }
}

/// Whether a frame has been drawn with key `n`: until then nobody can have read it.
pub fn is_drawn(n: u32) -> bool {
    keys().as_ref().and_then(|keys| keys.held.get(&n)).is_some_and(|key| key.is_drawn)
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
    keys().iter().flat_map(|keys| keys.held.values()).any(|key| text.contains(&*key.text) || text.contains(&*spelled(&key.text)))
}

/// What a call's answer may be, in the parts that matter here. The key is borrowed from the block: a key is
/// letters and dashes, so nothing of it is escaped, and an answer in which something is does not parse.
#[derive(Deserialize)]
struct Answer<'a> {
    #[serde(borrow)]
    parameters: Option<Parameters<'a>>,
    error: Option<IgnoredAny>,
    continues: Option<IgnoredAny>,
}

#[derive(Deserialize)]
struct Parameters<'a> {
    #[serde(borrow)]
    recovery_key: Option<&'a str>,
}

/// Reads the one answer of a call that makes a key, to its zero byte, and gives what the app may have of it:
/// an error as it came, or the key's number in the key's place. Empty: it was not read whole, is not
/// understood, or has a key where none belongs; the app cannot know what was done.
pub fn read_answer(from: &mut UnixStream) -> String {
    // The connection is made so that nothing waits on it, and the answer is waited for here.
    if from.set_nonblocking(false).is_err() {
        return String::new();
    }
    let answer = read_whole(from);
    let _ = from.set_nonblocking(true);
    answer
}

fn read_whole(from: &mut UnixStream) -> String {
    let mut block = Zeroizing::new(vec![0; MAX_ANSWER_BYTES]);
    let mut length = 0;
    let end = loop {
        if length == block.len() {
            return String::new();
        }
        match from.read(&mut block[length..]) {
            Ok(0) => return String::new(),
            Ok(n) => {
                if let Some(zero) = block[length..length + n].iter().position(|&b| b == 0) {
                    break length + zero;
                }
                length += n;
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return String::new(),
        }
    };
    answer_for_app(&block[..end])
}

fn answer_for_app(answer: &[u8]) -> String {
    let Ok(text) = std::str::from_utf8(answer) else { return String::new() };
    let Ok(parsed) = serde_json::from_str::<Answer>(text) else { return String::new() };
    let key = parsed.parameters.and_then(|p| p.recovery_key);
    match (parsed.error, key) {
        (Some(_), None) if !text.contains("recovery_key") => text.to_owned(),
        (None, Some(key)) if parsed.continues.is_none() && !key.is_empty() => {
            format!(r#"{{"parameters":{{"recovery_key":{}}}}}"#, hold(key))
        }
        _ => String::new(),
    }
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

    fn read(parts: &[&[u8]]) -> String {
        let (mut ours, mut theirs) = UnixStream::pair().unwrap();
        for part in parts {
            theirs.write_all(part).unwrap();
        }
        drop(theirs);
        read_answer(&mut ours)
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
        assert_eq!(build(n, 1).unwrap().as_str(), KEY);
        assert!(forget(n) && !forget(n));
        assert!(build(n, 1).is_none() && !is_drawn(n));
    }

    #[test]
    fn it_waits_on_a_connection_that_was_made_not_to() {
        let _alone = alone();
        let (mut ours, mut theirs) = UnixStream::pair().unwrap();
        ours.set_nonblocking(true).unwrap();
        let later = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            theirs.write_all(b"{\"parameters\":{\"recovery_key\":\"cbde\"}}\0").unwrap();
            theirs
        });
        let answer = read_answer(&mut ours);
        assert!(answer.starts_with(r#"{"parameters":{"recovery_key":"#), "{answer}");
        // And it is handed on as it came.
        assert_eq!(std::io::Read::read(&mut ours, &mut [0]).unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
        drop(later.join().unwrap());
    }

    #[test]
    fn an_error_passes_as_it_came_and_anything_else_is_nothing() {
        let _alone = alone();
        let refused = r#"{"error":"com.a.Refused","parameters":{"reason":"wrong","seconds":0}}"#;
        assert_eq!(read(&[refused.as_bytes(), b"\0"]), refused);
        let whole = format!(r#"{{"parameters":{{"recovery_key":"{KEY}"}}}}"#);
        for none in [
            "".to_owned(),
            whole.clone(),
            "{}\0".to_owned(),
            "8\0".to_owned(),
            "\0".to_owned(),
            r#"{"parameters":{"recovery_key":7}}"#.to_owned() + "\0",
            r#"{"parameters":{"recovery_key":""}}"#.to_owned() + "\0",
            r#"{"parameters":{"recovery_key":"cb\u0064e"}}"#.to_owned() + "\0",
            format!(r#"{{"continues":true,"parameters":{{"recovery_key":"{KEY}"}}}}"#) + "\0",
            format!(r#"{{"error":"a.B","parameters":{{"recovery_key":"{KEY}"}}}}"#) + "\0",
            format!(r#"{{"error":"a.B","more":{{"recovery_key":"{KEY}"}}}}"#) + "\0",
            format!("{}{whole}\0", " ".repeat(MAX_ANSWER_BYTES)),
        ] {
            assert_eq!(read(&[none.as_bytes()]), "", "{:.80}", none);
        }
        assert!(!is_in(KEY), "none of them is held");
    }

    #[test]
    fn a_key_is_drawn_once_a_frame_of_its_own_surface_is() {
        let _alone = alone();
        let n = hold(KEY);
        frame_drawn(1);
        assert!(!is_drawn(n), "not built");
        build(n, 1);
        frame_drawn(2);
        assert!(!is_drawn(n), "another surface's frame");
        frame_drawn(1);
        assert!(is_drawn(n));
    }

    #[test]
    fn it_is_found_as_written_and_as_spelled_until_it_is_wiped() {
        let _alone = alone();
        assert_eq!(spelled(KEY).as_str(), "c b d e f g h i, j k l n r t u v");
        let n = hold(KEY);
        assert!(is_in(&format!("Your key: {KEY}.")) && is_in(&spelled(KEY)) && !is_in("cbdefghi"));
        forget(n);
        assert!(!is_in(KEY));
    }
}
