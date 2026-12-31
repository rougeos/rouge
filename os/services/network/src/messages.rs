// SPDX-License-Identifier: GPL-3.0-only
//! The words of com.rougeos.Network.varlink as types. A call is parsed
//! straight into them, so that nothing a caller nests is walked and nothing
//! it sends comes back. The tests hold them to examples.jsonl.

use std::fmt;

use serde::de::value::MapAccessDeserializer;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;

pub const INTERFACE: &str = "com.rougeos.Network";
/// The longest call.
pub const CALL_MAX: usize = 4096;
/// The longest reply, as the interface promises it.
#[cfg(test)]
pub const REPLY_MAX: usize = 256 << 10;
/// The most networks that are shown.
pub const SHOWN_MAX: usize = 100;

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn to_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let all = three.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - three.len()));
        for place in 0..4 {
            let is_there = place <= three.len();
            out.push(if is_there { BASE64[(all >> (18 - 6 * place)) as usize & 63] as char } else { '=' });
        }
    }
    out
}

/// Whole groups of four, as RFC 4648 writes them, and nothing else.
fn from_base64(text: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len());
    let (groups, []) = text.as_chunks::<4>() else { return None };
    for (i, four) in groups.iter().enumerate() {
        let pad = if i + 1 == groups.len() { four.iter().rev().take_while(|c| **c == b'=').count() } else { 0 };
        if pad > 2 {
            return None;
        }
        let mut all = 0u32;
        for c in &four[..4 - pad] {
            all = all << 6 | BASE64.iter().position(|b| b == c)? as u32;
        }
        all <<= 6 * pad;
        let bytes = all.to_be_bytes();
        if bytes[4 - pad..].iter().any(|b| *b != 0) {
            return None;
        }
        out.extend_from_slice(&bytes[1..4 - pad]);
    }
    Some(out)
}

/// A password: never printed. Its memory is overwritten when it is given back,
/// as all of the service's is (main.rs).
#[derive(PartialEq, Eq)]
pub struct Secret(Vec<u8>);

impl Secret {
    /// From the JSON string as it stands in the message. 1 to 63 bytes of text, or 64 hexadecimal digits;
    /// whether a short one will do depends on the network.
    fn read(json: &str) -> Result<Secret, End> {
        const NO: End = End::Refused(Refused::Value("password"));
        let text = json.strip_prefix('"').and_then(|t| t.strip_suffix('"')).ok_or(End::BadRequest)?.as_bytes();
        // Some writers of JSON put `\/` for `/`; base64 has nothing else to escape.
        let mut plain = Vec::with_capacity(text.len());
        for (i, c) in text.iter().enumerate() {
            if *c != b'\\' {
                plain.push(*c);
            } else if text.get(i + 1) != Some(&b'/') {
                return Err(NO);
            }
        }
        let secret = from_base64(&plain).map(Secret).ok_or(NO)?;
        let is_text = std::str::from_utf8(&secret.0).is_ok_and(|t| !t.contains('\0'));
        match secret.0.len() {
            1..=63 if is_text => Ok(secret),
            64 if secret.0.iter().all(u8::is_ascii_hexdigit) => Ok(secret),
            _ => Err(NO),
        }
    }

    pub fn text(&self) -> &str {
        std::str::from_utf8(&self.0).expect("read as text")
    }

    /// Whether WPA2 takes it: 8 to 63 characters of ASCII that can be typed, or
    /// the 64 digits.
    pub fn is_for_wpa2(&self) -> bool {
        self.0.len() >= 8 && self.0.iter().all(|c| matches!(c, b' '..=b'~'))
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a password")
    }
}

/// A network's name, to show and to compare.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Name {
    text: String,
    bytes: String,
}

impl Name {
    pub fn new(bytes: &[u8]) -> Name {
        // Not shown: control characters, line and paragraph separators, what
        // turns the direction of writing, and what is not seen at all
        // (Unicode's Default_Ignorable_Code_Point), but for the 16 marks that
        // choose between a character's shapes: many an emoji has one.
        let is_unseen = |c: char| {
            c.is_control()
                || matches!(c, '\u{AD}' | '\u{34F}' | '\u{61C}' | '\u{115F}' | '\u{1160}' | '\u{17B4}' | '\u{17B5}' | '\u{180B}'..='\u{180F}'
                    | '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{3164}' | '\u{FEFF}' | '\u{FFA0}'
                    | '\u{FFF0}'..='\u{FFFB}' | '\u{1BCA0}'..='\u{1BCA3}' | '\u{1D173}'..='\u{1D17A}' | '\u{E0000}'..='\u{E0FFF}')
        };
        let text = String::from_utf8_lossy(bytes).chars().map(|c| if is_unseen(c) { '\u{FFFD}' } else { c }).collect();
        Name { text, bytes: to_base64(bytes) }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Security {
    Open,
    Password,
    Enterprise,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(clippy::enum_variant_names)] // the interface's words
pub enum Internet {
    Offline,
    Unknown,
    SignIn,
    NoInternet,
    Online,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cable {
    None,
    Unplugged,
    Joining,
    Joined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HeldBy {
    Switch,
}

/// The file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct State {
    pub version: u8,
    pub kept: bool,
    pub saved: u64,
    pub internet: Internet,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub internet_checked: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sign_in_open: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metered: Option<bool>,
    pub cable: Cable,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wifi: Option<Wifi>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Wifi {
    pub on: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held_off_by: Option<HeldBy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joined: Option<Joined>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joining: Option<Joining>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Joined {
    pub name: Name,
    pub security: Security,
    pub bars: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
    pub addresses: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Joining {
    pub name: Name,
    pub security: Security,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
    pub asked: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Seen {
    pub name: Name,
    pub security: Security,
    pub bars: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrong_password: Option<bool>,
}

/// One answer of `Look`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Near {
    pub networks: Vec<Seen>,
    pub is_looking: bool,
    pub is_complete: bool,
}

/// Who saved a network first, for the one who asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SavedBy {
    Me,
    Another,
    Unknown,
}

/// One saved network.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Saved {
    pub network: String,
    pub revision: u64,
    pub name: Name,
    pub security: Security,
    pub join_by_itself: bool,
    pub wrong_password: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    pub saved_by: SavedBy,
    pub may: Vec<May>,
}

/// What a caller may do with a saved network.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum May {
    Change,
    Forget,
    Password,
}

/// What somebody asks for, once it has been read.
#[derive(Debug, PartialEq, Eq)]
pub enum Call {
    Look,
    Do(Wish),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Wish {
    /// `is_open`: without a password; otherwise with one password for all,
    /// which may be missing for a network that is saved.
    Join { name: Vec<u8>, is_open: bool, password: Option<Secret> },
    JoinSaved { network: String, password: Option<Secret> },
    Leave,
    SetWifi(bool),
    CheckInternet,
    /// `by_administrator`, here and below: no, until somebody has asked.
    ListSaved { by_administrator: bool },
    Change { network: String, revision: u64, join_by_itself: Option<bool> },
    Forget { network: String, revision: u64, by_administrator: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Of `Join`, also where the network was saved already.
    Joined { network: Option<String>, password_saved: bool },
    /// Of `JoinSaved`.
    JoinedSaved { password_saved: bool },
    /// Of `CheckInternet`.
    Internet(Internet),
    /// Of `ListSaved`.
    Saved { networks: Vec<Saved>, revision: u64 },
    /// Of `Change`.
    Changed { revision: u64 },
    Done,
    End(End),
}

/// Every end that is not a success.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Refused(Refused),
    Unavailable(Unavailable),
    NotJoined(NotJoined),
    NotKnown,
    BadRequest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    NotAllowed,
    NotAdministrator,
    Changed,
    /// The parameter that cannot be like that.
    Value(&'static str),
    Unsupported,
    Full,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Unavailable {
    NoDevice,
    Off,
    HeldOff,
    NotRunning,
    Busy,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NotJoined {
    WrongPassword,
    OutOfReach,
    Refused,
    NoAddress,
    TimedOut,
    Replaced,
    Interrupted,
}

/// An object and nothing else: serde's derived readers also take a struct
/// written as an array, which Varlink does not.
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Object<T>, D::Error> {
        struct V<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for V<T> {
            type Value = Object<T>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, a: A) -> Result<Object<T>, A::Error> {
                T::deserialize(MapAccessDeserializer::new(a)).map(Object)
            }
        }
        d.deserialize_map(V(std::marker::PhantomData))
    }
}

fn read<'a, T: Deserialize<'a>>(json: &'a str) -> Result<T, End> {
    serde_json::from_str::<Object<T>>(json).map(|Object(t)| t).map_err(|_| End::BadRequest)
}

/// No `oneway` and no `upgrade`: one call a connection.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope<'a> {
    method: String,
    #[serde(borrow)]
    parameters: Option<&'a RawValue>,
    #[serde(default)]
    more: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nothing {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JoinParameters<'a> {
    name: String,
    security: Security,
    #[serde(borrow)]
    password: Option<&'a RawValue>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JoinSavedParameters<'a> {
    network: String,
    #[serde(borrow)]
    password: Option<&'a RawValue>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SetWifiParameters {
    on: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChangeParameters {
    network: String,
    revision: u64,
    join_by_itself: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ForgetParameters {
    network: String,
    revision: u64,
}

/// A saved network, as `Saved` calls it.
fn network(id: String) -> Result<String, End> {
    let is_one = (1..=64).contains(&id.len()) && id.bytes().all(|c| c.is_ascii_alphanumeric());
    if is_one { Ok(id) } else { Err(End::Refused(Refused::Value("network"))) }
}

fn password(json: Option<&RawValue>) -> Result<Option<Secret>, End> {
    json.map(|p| Secret::read(p.get())).transpose()
}

pub fn parse(message: &[u8]) -> Result<Call, End> {
    let message = std::str::from_utf8(message).map_err(|_| End::BadRequest)?;
    let envelope: Envelope = read(message)?;
    let method = envelope.method.strip_prefix(INTERFACE).and_then(|m| m.strip_prefix('.')).ok_or(End::BadRequest)?;
    let parameters = envelope.parameters.map_or("{}", RawValue::get);
    if envelope.more != (method == "Look") {
        return Err(End::BadRequest);
    }
    Ok(match method {
        "Look" => {
            let Nothing {} = read(parameters)?;
            Call::Look
        }
        "Join" => {
            let p: JoinParameters = read(parameters)?;
            let name = from_base64(p.name.as_bytes()).filter(|n| (1..=32).contains(&n.len())).ok_or(End::Refused(Refused::Value("name")))?;
            let password = password(p.password)?;
            match p.security {
                Security::Open if password.is_some() => return Err(End::Refused(Refused::Value("password"))),
                Security::Open | Security::Password => Call::Do(Wish::Join { name, is_open: p.security == Security::Open, password }),
                Security::Enterprise | Security::Other => return Err(End::Refused(Refused::Unsupported)),
            }
        }
        "JoinSaved" => {
            let p: JoinSavedParameters = read(parameters)?;
            Call::Do(Wish::JoinSaved { network: network(p.network)?, password: password(p.password)? })
        }
        "Leave" => {
            let Nothing {} = read(parameters)?;
            Call::Do(Wish::Leave)
        }
        "SetWifi" => {
            let p: SetWifiParameters = read(parameters)?;
            Call::Do(Wish::SetWifi(p.on))
        }
        "CheckInternet" => {
            let Nothing {} = read(parameters)?;
            Call::Do(Wish::CheckInternet)
        }
        "ListSaved" => {
            let Nothing {} = read(parameters)?;
            Call::Do(Wish::ListSaved { by_administrator: false })
        }
        "Change" => {
            let p: ChangeParameters = read(parameters)?;
            Call::Do(Wish::Change { network: network(p.network)?, revision: p.revision, join_by_itself: p.join_by_itself })
        }
        "Forget" => {
            let p: ForgetParameters = read(parameters)?;
            Call::Do(Wish::Forget { network: network(p.network)?, revision: p.revision, by_administrator: false })
        }
        _ => return Err(End::BadRequest),
    })
}

fn text(v: &impl Serialize) -> String {
    serde_json::to_string(v).expect("strings, numbers and booleans")
}

impl State {
    pub fn text(&self) -> String {
        text(self)
    }
}

impl Near {
    pub fn text(&self) -> String {
        #[derive(Serialize)]
        struct One<'a> {
            parameters: &'a Near,
            continues: bool,
        }
        text(&One { parameters: self, continues: true })
    }
}

impl Reply {
    pub fn text(&self) -> String {
        #[derive(Serialize)]
        struct Good<'a> {
            parameters: Parameters<'a>,
        }
        #[derive(Default, Serialize)]
        struct Parameters<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            network: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            password_saved: Option<bool>,
            #[serde(skip_serializing_if = "Option::is_none")]
            internet: Option<Internet>,
            #[serde(skip_serializing_if = "Option::is_none")]
            networks: Option<&'a [Saved]>,
            #[serde(skip_serializing_if = "Option::is_none")]
            revision: Option<u64>,
        }
        let parameters = match self {
            Reply::Joined { network, password_saved } => Parameters { network: network.as_deref(), password_saved: Some(*password_saved), ..Parameters::default() },
            Reply::JoinedSaved { password_saved } => Parameters { password_saved: Some(*password_saved), ..Parameters::default() },
            Reply::Internet(internet) => Parameters { internet: Some(*internet), ..Parameters::default() },
            Reply::Saved { networks, revision } => Parameters { networks: Some(networks), revision: Some(*revision), ..Parameters::default() },
            Reply::Changed { revision } => Parameters { revision: Some(*revision), ..Parameters::default() },
            Reply::Done => Parameters::default(),
            Reply::End(end) => return end.text(),
        };
        text(&Good { parameters })
    }
}

impl End {
    pub fn text(&self) -> String {
        #[derive(Serialize)]
        struct Bad<T> {
            error: String,
            parameters: T,
        }
        #[derive(Serialize)]
        struct Reason<T> {
            reason: T,
            #[serde(skip_serializing_if = "Option::is_none")]
            field: Option<&'static str>,
        }
        #[derive(Serialize)]
        struct Nothing {}
        let error = |name: &str| format!("{INTERFACE}.{name}");
        match self {
            End::Refused(why) => {
                let (reason, field) = match why {
                    Refused::NotAllowed => ("not_allowed", None),
                    Refused::NotAdministrator => ("not_administrator", None),
                    Refused::Changed => ("changed", None),
                    Refused::Value(field) => ("value", Some(*field)),
                    Refused::Unsupported => ("unsupported", None),
                    Refused::Full => ("full", None),
                };
                text(&Bad { error: error("Refused"), parameters: Reason { reason, field } })
            }
            End::Unavailable(reason) => text(&Bad { error: error("Unavailable"), parameters: Reason { reason, field: None } }),
            End::NotJoined(reason) => text(&Bad { error: error("NotJoined"), parameters: Reason { reason, field: None } }),
            End::NotKnown => text(&Bad { error: error("NotKnown"), parameters: Nothing {} }),
            End::BadRequest => text(&Bad { error: error("BadRequest"), parameters: Nothing {} }),
        }
    }
}
