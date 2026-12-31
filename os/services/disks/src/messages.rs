// SPDX-License-Identifier: GPL-3.0-only
//! The words of com.rougeos.Disks.varlink as types. A call is parsed straight
//! into them, so that nothing a caller nests is walked and nothing it sends
//! comes back. The tests hold them to examples.jsonl.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const INTERFACE: &str = "com.rougeos.Disks";
/// The longest call.
pub const CALL_MAX: usize = 4096;
/// The longest name that is shown, in characters.
const NAME_MAX: usize = 64;

/// Text by whoever made or named a disk, made fit to be shown.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Name {
    text: String,
    is_exact: bool,
}

/// What would show nothing, break the line, or turn what stands after it round.
fn cannot_be_shown(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{ad}' | '\u{61c}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}')
}

impl Name {
    pub fn text(&self) -> &str {
        &self.text
    }

    /// None: there is nothing in it to be shown.
    pub fn of(bytes: &[u8]) -> Option<Name> {
        // A label is filled up with spaces or zeros on some file systems.
        let end = bytes.iter().rposition(|b| !matches!(b, 0 | b' ')).map_or(0, |last| last + 1);
        let bytes = bytes[..end].trim_ascii_start();
        let read = String::from_utf8_lossy(bytes);
        let mut is_exact = matches!(read, std::borrow::Cow::Borrowed(_));
        let mut text = String::new();
        for (i, c) in read.chars().enumerate() {
            if i == NAME_MAX {
                is_exact = false;
                break;
            }
            is_exact &= !cannot_be_shown(c);
            text.push(if cannot_be_shown(c) { char::REPLACEMENT_CHARACTER } else { c });
        }
        let is_seen = text.chars().any(|c| !c.is_whitespace() && c != char::REPLACEMENT_CHARACTER);
        is_seen.then_some(Name { text, is_exact })
    }
}

macro_rules! words {
    ($($(#[$note:meta])* $name:ident { $($word:ident),* $(,)? })*) => {$(
        $(#[$note])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($word),* }
    )*};
}

words! {
    Kind { Stick, Disk, Card, Optical }
    VolumeState { Closed, Opening, Open, Closing, Encrypted, NotReadable, Failed }
    ReadOnly { Switch, FileSystem, NotClean, Hibernated, Fault }
    AskedBy { Person, SignOut, Shutdown }
    Ended { Done, Busy, Gone, Failed }
    Power { Off, On }
    Writing { No, Yes, NotKnown }
    Rest { Soon, Closed }
    Why { Writing, Open }
    Step { Asking, Writing }
    /// Of a whole disk.
    Safety { Safe, NotSafe, NotKnown }
    /// What this service does that an older one did not.
    Can { SharedOpen }
    /// Why a call was not accepted.
    Refused { Gone, Behind, Locked, Encrypted, NotReadable, Closing, NotAllowed }
    /// Why nothing can be done now.
    Unavailable { NotRunning, Busy }
}

/// One person's file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(Deserialize), serde(deny_unknown_fields))]
pub struct State {
    pub version: u32,
    pub written: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can: Option<Vec<Can>>,
    pub disks: Vec<Disk>,
    pub ejected: Vec<Ejected>,
    pub vanished: Vec<Vanished>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(Deserialize), serde(deny_unknown_fields))]
pub struct Disk {
    pub attachment: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    pub number: u32,
    pub kind: Kind,
    pub size: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub also_open_for: Option<Vec<String>>,
    pub volumes: Vec<Volume>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closing: Option<Closing>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taking_out: Option<TakingOut>,
}

/// Whether it can be taken out as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(Deserialize), serde(deny_unknown_fields))]
pub struct TakingOut {
    pub now: Safety,
    pub since: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<Why>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(Deserialize), serde(deny_unknown_fields))]
pub struct Volume {
    pub volume: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    pub number: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_system: Option<String>,
    pub size: u64,
    pub state: VolumeState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_only: Option<ReadOnly>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rest: Option<Rest>,
}

/// A volume as it was, of a disk that was ejected or has gone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(Deserialize), serde(deny_unknown_fields))]
pub struct Label {
    pub volume: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    pub number: u32,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(Deserialize), serde(deny_unknown_fields))]
pub struct Closing {
    pub eject: u64,
    pub asked_by: AskedBy,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked_by_other: Option<String>,
    pub written: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<Step>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(Deserialize), serde(deny_unknown_fields))]
pub struct Ejected {
    pub attachment: String,
    pub eject: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    pub number: u32,
    pub kind: Kind,
    pub size: u64,
    pub volumes: Vec<Label>,
    pub asked_by: AskedBy,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked_by_other: Option<String>,
    pub end: Ended,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub busy: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held_by: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_sleep: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power: Option<Power>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(Deserialize), serde(deny_unknown_fields))]
pub struct Vanished {
    pub vanished: u64,
    pub attachment: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    pub number: u32,
    pub kind: Kind,
    pub size: u64,
    pub volumes: Vec<Label>,
    pub was_open: bool,
    pub was_writing: Writing,
    pub during_sleep: bool,
}

/// What somebody asks for. The two names are of the form that the service
/// gives, and nothing else gets this far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wish {
    Open { volume: String, rests: bool },
    MayRest { volume: String, written: u64 },
    Eject { attachment: String },
}

/// Every end of a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    Opened { opening: u64, folder: String, read_only: Option<ReadOnly> },
    MayRest { is_soon: bool },
    Ejected { eject: u64, power: Power, asked_by_other: Option<String> },
    /// `end` is never `Done`. The volumes and who holds them only with `Busy`.
    NotEjected { eject: u64, end: Ended, volumes: Option<Vec<String>>, held_by: Option<Vec<String>>, asked_by_other: Option<String> },
    NotOpened,
    Refused(Refused),
    Unavailable(Unavailable),
    NotKnown,
    BadRequest,
}

impl Reply {
    pub fn text(&self) -> String {
        // What there is not is left out.
        let there = |mut parameters: Value| {
            parameters.as_object_mut().into_iter().for_each(|p| p.retain(|_, v| !v.is_null()));
            parameters
        };
        let answer = |parameters| json!({ "parameters": there(parameters) });
        let error = |name: &str, parameters| json!({ "error": format!("{INTERFACE}.{name}"), "parameters": there(parameters) });
        match self {
            Reply::Opened { opening, folder, read_only } => answer(json!({ "opening": opening, "folder": folder, "read_only": read_only })),
            Reply::MayRest { is_soon } => answer(json!({ "is_soon": is_soon })),
            Reply::Ejected { eject, power, asked_by_other } => answer(json!({ "eject": eject, "power": power, "asked_by_other": asked_by_other })),
            Reply::NotEjected { eject, end, volumes, held_by, asked_by_other } => {
                error("NotEjected", json!({ "eject": eject, "reason": end, "volumes": volumes, "held_by": held_by, "asked_by_other": asked_by_other }))
            }
            Reply::NotOpened => error("NotOpened", json!({})),
            Reply::Refused(reason) => error("Refused", json!({ "reason": reason })),
            Reply::Unavailable(reason) => error("Unavailable", json!({ "reason": reason })),
            Reply::NotKnown => error("NotKnown", json!({})),
            Reply::BadRequest => error("BadRequest", json!({})),
        }
        .to_string()
    }
}

#[derive(Deserialize)]
struct Call {
    method: String,
    parameters: Option<Parameters>,
    // One reply, whatever is said here; a call that wants none is not taken.
    #[serde(default)]
    oneway: bool,
    #[serde(default)]
    more: bool,
    #[serde(default)]
    upgrade: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Parameters {
    volume: Option<String>,
    attachment: Option<String>,
    rests: Option<bool>,
    written: Option<u64>,
}

/// Whether it can be a name of ours: what is not is never looked for.
fn is_name(name: &str) -> bool {
    (1..=64).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

pub fn parse(message: &[u8]) -> Result<Wish, Reply> {
    let call: Call = serde_json::from_slice(message).map_err(|_| Reply::BadRequest)?;
    if call.oneway || call.more || call.upgrade {
        return Err(Reply::BadRequest);
    }
    let method = call.method.strip_prefix(INTERFACE).and_then(|m| m.strip_prefix('.'));
    let wish = match (method, call.parameters) {
        (Some("Open"), Some(Parameters { volume: Some(volume), attachment: None, rests, written: None })) if is_name(&volume) => Wish::Open { volume, rests: rests == Some(true) },
        (Some("MayRest"), Some(Parameters { volume: Some(volume), attachment: None, rests: None, written: Some(written) })) if is_name(&volume) => Wish::MayRest { volume, written },
        (Some("Eject"), Some(Parameters { attachment: Some(attachment), volume: None, rests: None, written: None })) if is_name(&attachment) => Wish::Eject { attachment },
        _ => return Err(Reply::BadRequest),
    };
    Ok(wish)
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;

    fn examples() -> BTreeMap<String, Value> {
        let lines = include_str!("../examples.jsonl").lines();
        lines.map(|line| serde_json::from_str::<Value>(line).unwrap()).map(|v| (v["name"].as_str().unwrap().to_owned(), v)).collect()
    }

    /// Every line of the examples is what the code reads or writes, and every
    /// end that the code has is in the examples.
    #[test]
    fn the_examples_are_the_code() {
        let mut left = examples();
        let mut take = |name: &str| left.remove(name).unwrap_or_else(|| panic!("no example {name}"));

        assert_eq!(parse(take("open")["request"].to_string().as_bytes()), Ok(Wish::Open { volume: "3f9a1c2b-41-p1".into(), rests: false }));
        assert_eq!(parse(take("open-rests")["request"].to_string().as_bytes()), Ok(Wish::Open { volume: "3f9a1c2b-41-p1".into(), rests: true }));
        assert_eq!(parse(take("may-rest")["request"].to_string().as_bytes()), Ok(Wish::MayRest { volume: "3f9a1c2b-41-p1".into(), written: 812404000 }));
        assert_eq!(parse(take("eject")["request"].to_string().as_bytes()), Ok(Wish::Eject { attachment: "3f9a1c2b-41".into() }));

        let folder = "/run/media/ann/3f9a1c2b-41-p1-417".to_owned();
        let (opening, eject) = (812300417, 812350003);
        let not = |end, volumes| Reply::NotEjected { eject, end, volumes, held_by: None, asked_by_other: None };
        let (p2, bob) = (|| Some(vec!["3f9a1c2b-41-p2".to_owned()]), || Some("bob".to_owned()));
        let mut replies = vec![
            ("open-done".to_owned(), Reply::Opened { opening, folder: folder.clone(), read_only: None }),
            ("open-done-read-only".into(), Reply::Opened { opening, folder, read_only: Some(ReadOnly::NotClean) }),
            ("not-opened".into(), Reply::NotOpened),
            ("may-rest-soon".into(), Reply::MayRest { is_soon: true }),
            ("may-rest-not-soon".into(), Reply::MayRest { is_soon: false }),
            ("eject-done".into(), Reply::Ejected { eject, power: Power::Off, asked_by_other: None }),
            ("eject-done-power-on".into(), Reply::Ejected { eject, power: Power::On, asked_by_other: None }),
            ("eject-done-asked-by-other".into(), Reply::Ejected { eject, power: Power::Off, asked_by_other: bob() }),
            ("not-ejected-busy".into(), not(Ended::Busy, p2())),
            ("not-ejected-busy-held-by".into(), Reply::NotEjected { eject, end: Ended::Busy, volumes: p2(), held_by: Some(vec!["bob".into()]), asked_by_other: None }),
            ("not-ejected-busy-asked-by-other".into(), Reply::NotEjected { eject, end: Ended::Busy, volumes: p2(), held_by: None, asked_by_other: bob() }),
            ("not-ejected-gone".into(), not(Ended::Gone, None)),
            ("not-ejected-failed".into(), not(Ended::Failed, None)),
            ("not-known".into(), Reply::NotKnown),
            ("bad-request".into(), Reply::BadRequest),
        ];
        use Refused::*;
        for why in [Gone, Behind, Locked, Encrypted, NotReadable, Closing, NotAllowed] {
            replies.push((format!("refused-{}", json!(why).as_str().unwrap().replace('_', "-")), Reply::Refused(why)));
        }
        for why in [Unavailable::NotRunning, Unavailable::Busy] {
            replies.push((format!("unavailable-{}", json!(why).as_str().unwrap().replace('_', "-")), Reply::Unavailable(why)));
        }
        for (name, reply) in replies {
            assert_eq!(serde_json::from_str::<Value>(&reply.text()).unwrap(), take(&name)["answer"], "{name}");
        }

        // An older service says it, so whoever reads its answers keeps the example.
        assert_eq!(take("refused-in-use")["answer"]["parameters"]["reason"], "in_use");

        // What is left is states: read into the types, with no field that they
        // do not have, and written again as they were.
        // (One of a newer service has a word that is not ours: it is for readers.)
        for (name, example) in left.into_iter().filter(|(name, _)| !name.starts_with("state-newer-service")) {
            let state: State = serde_json::from_value(example["state"].clone()).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(serde_json::to_value(&state).unwrap(), example["state"], "{name}");
        }
    }

    #[test]
    fn a_call_that_is_not_ours_is_a_bad_request() {
        let call = |method: &str, parameters: &str| format!(r#"{{"method":"com.rougeos.Disks.{method}","parameters":{parameters}}}"#);
        let long = format!(r#"{{"volume":"{}"}}"#, "a".repeat(65));
        let mut wrong = vec![String::new(), "[]".into(), "{}".into(), "\0".into(), r#"{"method":"com.rougeos.Disks.Open"}"#.into(), r#"{"method":"com.rougeos.Network.Open","parameters":{"volume":"a"}}"#.into()];
        for (method, parameters) in [
            ("Open", "{}"), ("Open", r#"{"attachment":"a"}"#), ("Open", r#"{"volume":"a","attachment":"a"}"#), ("Open", r#"{"volume":null}"#), ("Open", r#"{"volume":1}"#),
            ("Open", r#"{"volume":""}"#), ("Open", r#"{"volume":"../a"}"#), ("Open", r#"{"volume":"a b"}"#), ("Open", r#"{"volume":"é"}"#), ("Open", r#"{"volume":"a","force":true}"#), ("Open", &long),
            ("Open", r#"{"volume":"a","written":1}"#), ("MayRest", r#"{"volume":"a"}"#), ("MayRest", r#"{"written":1}"#), ("MayRest", r#"{"volume":"a","written":-1}"#),
            ("Eject", r#"{"volume":"a"}"#), ("open", r#"{"volume":"a"}"#), ("Format", r#"{"volume":"a"}"#), ("", "{}"),
        ] {
            wrong.push(call(method, parameters));
        }
        for flag in ["oneway", "more", "upgrade"] {
            wrong.push(call("Open", r#"{"volume":"a"}"#).replacen('{', &format!(r#"{{"{flag}":true,"#), 1));
        }
        for text in wrong {
            assert_eq!(parse(text.as_bytes()), Err(Reply::BadRequest), "{text}");
        }
    }

    #[test]
    fn a_name_can_be_shown() {
        let name = |bytes: &[u8]| Name::of(bytes).map(|n| (n.text, n.is_exact));
        let is = |text: &str, is_exact| Some((text.to_owned(), is_exact));
        assert_eq!(name(b"HOLIDAY"), is("HOLIDAY", true));
        assert_eq!(name(b"  MY DISK   \0\0"), is("MY DISK", true));
        assert_eq!(name("Été 写真 👩‍🚀".as_bytes()), is("Été 写真 👩‍🚀", true));
        assert_eq!(name(b"Caf\xe9"), is("Caf\u{fffd}", false));
        assert_eq!(name("a\nb\u{202e}c\u{2066}d\u{200b}e\x1b[1m".as_bytes()), is("a\u{fffd}b\u{fffd}c\u{fffd}d\u{fffd}e\u{fffd}[1m", false));
        assert_eq!(name("é".repeat(64).as_bytes()), is(&"é".repeat(64), true));
        assert_eq!(name("é".repeat(65).as_bytes()), is(&"é".repeat(64), false));
        // Nothing to be seen: as if there were none.
        for nothing in [&b""[..], b"   ", b"\0\0", "\u{200b}\u{feff}".as_bytes(), b"\xff\xfe", "\u{3000}".as_bytes()] {
            assert_eq!(name(nothing), None, "{nothing:?}");
        }
    }

    /// Every word of the interface file is one of the code's, and the other way.
    #[test]
    fn the_words_are_the_interface_files() {
        let idl: String = include_str!("../com.rougeos.Disks.varlink").lines().filter(|l| !l.trim_start().starts_with('#')).collect::<Vec<_>>().join("\n");
        let of = |name: &str| -> BTreeSet<String> {
            let rest = idl.split_once(&format!("type {name} (")).unwrap().1;
            rest.split_once(')').unwrap().0.split(',').map(|w| w.trim().to_owned()).collect()
        };
        macro_rules! check {
            ($($name:ident: $($word:ident)*;)*) => {$(
                let ours: BTreeSet<String> = [$($name::$word),*].iter().map(|w| json!(w).as_str().unwrap().to_owned()).collect();
                assert_eq!(ours, of(stringify!($name)));
            )*};
        }
        check! {
            Kind: Stick Disk Card Optical;
            VolumeState: Closed Opening Open Closing Encrypted NotReadable Failed;
            ReadOnly: Switch FileSystem NotClean Hibernated Fault;
            AskedBy: Person SignOut Shutdown;
            Ended: Done Busy Gone Failed;
            Power: Off On;
            Writing: No Yes NotKnown;
            Can: SharedOpen;
        }
    }
}
