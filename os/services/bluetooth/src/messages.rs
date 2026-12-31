// SPDX-License-Identifier: GPL-3.0-only
//! The words of com.rougeos.Bluetooth.varlink as types. The tests hold them to
//! examples.jsonl.

use serde::{Deserialize, Serialize};

pub const INTERFACE: &str = "com.rougeos.Bluetooth";
/// The longest call.
pub const CALL_MAX: usize = 4096;
pub const DEVICES_MAX: usize = 64;
pub const FOUND_MAX: usize = 32;
const NAME_MAX: usize = 64;

/// In the order in which the lists are sorted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Keyboard,
    Mouse,
    Headphones,
    Speaker,
    Gamepad,
    Phone,
    Computer,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Name {
    pub text: String,
}

impl Name {
    /// As it may be shown: control characters and line ends are spaces, what
    /// turns the direction of writing or is not seen is gone, 64 characters at
    /// the most. None: nothing is left.
    pub fn of(text: &str) -> Option<Name> {
        let is_gone = |c: char| {
            matches!(c, '\u{AD}' | '\u{34F}' | '\u{61C}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{206F}' | '\u{FEFF}')
        };
        let shown: String = text
            .chars()
            .filter(|c| !is_gone(*c))
            .map(|c| if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') { ' ' } else { c })
            .take(NAME_MAX)
            .collect();
        let shown = shown.trim();
        (!shown.is_empty()).then(|| Name { text: shown.to_owned() })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Power {
    On,
    OnForKeyboard,
    Off,
    OffBySwitch,
    NoAdapter,
}

impl Power {
    pub fn is_on(self) -> bool {
        matches!(self, Power::On | Power::OnForKeyboard)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Link {
    NotConnected,
    Connecting,
    Connected,
}

/// Who paired it first, for the one who is told: never a name or a number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PairedBy {
    Me,
    Another,
    #[default]
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    pub device: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    pub number: u32,
    pub kind: Kind,
    pub link: Link,
    pub has_failed: bool,
    pub is_last_keyboard: bool,
    pub is_last_pointer: bool,
    pub paired_by: PairedBy,
    pub may: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watched {
    pub power: Power,
    pub off_leaves_no_keyboard: bool,
    pub off_leaves_no_pointer: bool,
    pub devices: Vec<Device>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    pub found: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    pub number: u32,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionKind {
    Compare,
    TypeOnDevice,
    TypeNumberHere,
    TypeCodeHere,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub question: u64,
    pub kind: QuestionKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub typed: Option<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pairing {
    pub found: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<Question>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum End {
    Paired,
    RefusedHere,
    RefusedByDevice,
    OutOfReach,
    TimedOut,
    NotKnown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ended {
    pub number: u64,
    pub found: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    pub end: End,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Added {
    pub session: String,
    pub is_searching: bool,
    pub found: Vec<Found>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pairing: Option<Pairing>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended: Option<Ended>,
}

/// The state file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub version: u32,
    pub has_adapter: bool,
    pub on: bool,
    pub changed: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    NotAllowed,
    Locked,
    Changed,
    /// Only an administrator may: somebody else paired the device.
    NotAdministrator,
    Value(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unavailable {
    NoAdapter,
    Off,
    HeldOff,
    NotRunning,
    Busy,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped {
    Locked,
    Sleep,
    Behind,
    Off,
    NoAdapter,
    NotRunning,
    TooLong,
}

/// How a call ends without success.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Refused(Refused),
    Unavailable(Unavailable),
    Stopped(Stopped),
    NotKnown,
    BadRequest,
}

impl Fault {
    pub fn text(self) -> String {
        let (error, parameters) = match self {
            Fault::Refused(why) => {
                let (reason, field) = match why {
                    Refused::NotAllowed => ("not_allowed", None),
                    Refused::Locked => ("locked", None),
                    Refused::Changed => ("changed", None),
                    Refused::NotAdministrator => ("not_administrator", None),
                    Refused::Value(field) => ("value", Some(field)),
                };
                let mut p = serde_json::json!({ "reason": reason });
                if let Some(field) = field {
                    p["field"] = field.into();
                }
                ("Refused", p)
            }
            Fault::Unavailable(why) => {
                let reason = match why {
                    Unavailable::NoAdapter => "no_adapter",
                    Unavailable::Off => "off",
                    Unavailable::HeldOff => "held_off",
                    Unavailable::NotRunning => "not_running",
                    Unavailable::Busy => "busy",
                    Unavailable::Failed => "failed",
                };
                ("Unavailable", serde_json::json!({ "reason": reason }))
            }
            Fault::Stopped(why) => {
                let reason = match why {
                    Stopped::Locked => "locked",
                    Stopped::Sleep => "sleep",
                    Stopped::Behind => "behind",
                    Stopped::Off => "off",
                    Stopped::NoAdapter => "no_adapter",
                    Stopped::NotRunning => "not_running",
                    Stopped::TooLong => "too_long",
                };
                ("Stopped", serde_json::json!({ "reason": reason }))
            }
            Fault::NotKnown => ("NotKnown", serde_json::json!({})),
            Fault::BadRequest => ("BadRequest", serde_json::json!({})),
        };
        serde_json::json!({ "error": format!("{INTERFACE}.{error}"), "parameters": parameters }).to_string()
    }
}

/// A reply with parameters; `continues` for a call that goes on.
pub fn reply<T: Serialize>(parameters: &T, continues: bool) -> String {
    #[derive(Serialize)]
    struct Reply<'a, T> {
        parameters: &'a T,
        #[serde(skip_serializing_if = "is_false")]
        continues: bool,
    }
    fn is_false(b: &bool) -> bool {
        !*b
    }
    serde_json::to_string(&Reply { parameters, continues }).expect("our own values")
}

pub fn done() -> String {
    reply(&serde_json::json!({}), false)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    Watch,
    SetPower { on: bool },
    Connect { device: String },
    Disconnect { device: String },
    Forget { device: String },
    Add,
    Pair { session: String, found: String },
    Answer { session: String, question: u64, is_yes: bool, code: Option<String> },
    Cancel { session: String },
    Search { session: String },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Outer {
    method: String,
    #[serde(default)]
    parameters: Option<serde_json::Value>,
    #[serde(default)]
    more: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct None_ {}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OnP {
    on: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceP {
    device: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SessionP {
    session: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PairP {
    session: String,
    found: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AnswerP {
    session: String,
    question: u64,
    is_yes: bool,
    #[serde(default)]
    code: Option<String>,
}

pub fn parse(message: &[u8]) -> Result<Call, Fault> {
    let Outer { method, parameters, more } = serde_json::from_slice(message).map_err(|_| Fault::BadRequest)?;
    let method = method.strip_prefix(INTERFACE).and_then(|m| m.strip_prefix('.')).ok_or(Fault::BadRequest)?;
    if more != matches!(method, "Watch" | "Add") {
        return Err(Fault::BadRequest);
    }
    let parameters = parameters.unwrap_or_else(|| serde_json::json!({}));
    fn of<T: for<'a> Deserialize<'a>>(v: serde_json::Value) -> Result<T, Fault> {
        serde_json::from_value(v).map_err(|_| Fault::BadRequest)
    }
    Ok(match method {
        "Watch" => {
            of::<None_>(parameters)?;
            Call::Watch
        }
        "Add" => {
            of::<None_>(parameters)?;
            Call::Add
        }
        "SetPower" => Call::SetPower { on: of::<OnP>(parameters)?.on },
        "Connect" => Call::Connect { device: of::<DeviceP>(parameters)?.device },
        "Disconnect" => Call::Disconnect { device: of::<DeviceP>(parameters)?.device },
        "Forget" => Call::Forget { device: of::<DeviceP>(parameters)?.device },
        "Cancel" => Call::Cancel { session: of::<SessionP>(parameters)?.session },
        "Search" => Call::Search { session: of::<SessionP>(parameters)?.session },
        "Pair" => {
            let p = of::<PairP>(parameters)?;
            Call::Pair { session: p.session, found: p.found }
        }
        "Answer" => {
            let p = of::<AnswerP>(parameters)?;
            Call::Answer { session: p.session, question: p.question, is_yes: p.is_yes, code: p.code }
        }
        _ => return Err(Fault::BadRequest),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every line of examples.jsonl is what this code reads or writes.
    #[test]
    fn the_examples_are_held() {
        let text = include_str!("../examples.jsonl");
        let mut lines = 0;
        for line in text.lines() {
            let v: serde_json::Value = serde_json::from_str(line).unwrap();
            let name = v["name"].as_str().unwrap();
            lines += 1;
            if let Some(state) = v.get("state") {
                let read: State = serde_json::from_value(state.clone()).unwrap();
                assert_eq!(&serde_json::to_value(&read).unwrap(), state, "{name}");
            } else if let Some(request) = v.get("request") {
                parse(request.to_string().as_bytes()).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            } else {
                let answer = &v["answer"];
                if let Some(error) = answer.get("error") {
                    let reason = answer["parameters"]["reason"].as_str().unwrap_or_default();
                    let word = error.as_str().unwrap().rsplit('.').next().unwrap();
                    let fault = faults().into_iter().find(|f| {
                        let t: serde_json::Value = serde_json::from_str(&f.text()).unwrap();
                        t["error"] == *error && t["parameters"] == answer["parameters"]
                    });
                    assert!(fault.is_some(), "{name}: {word} {reason}");
                } else {
                    let p = &answer["parameters"];
                    let again = if p.get("power").is_some() {
                        serde_json::to_value(serde_json::from_value::<Watched>(p.clone()).unwrap()).unwrap()
                    } else if p.get("session").is_some() {
                        serde_json::to_value(serde_json::from_value::<Added>(p.clone()).unwrap()).unwrap()
                    } else {
                        assert_eq!(p, &serde_json::json!({}), "{name}");
                        continue;
                    };
                    assert_eq!(&again, p, "{name}");
                }
            }
        }
        assert!(lines > 60, "{lines}");
    }

    fn faults() -> Vec<Fault> {
        use Fault::{BadRequest, NotKnown};
        let refused = [Refused::NotAllowed, Refused::Locked, Refused::Changed, Refused::NotAdministrator, Refused::Value("code")].map(Fault::Refused);
        let unavailable = [Unavailable::NoAdapter, Unavailable::Off, Unavailable::HeldOff, Unavailable::NotRunning, Unavailable::Busy, Unavailable::Failed]
            .map(Fault::Unavailable);
        let stopped = [Stopped::Locked, Stopped::Sleep, Stopped::Behind, Stopped::Off, Stopped::NoAdapter, Stopped::NotRunning, Stopped::TooLong]
            .map(Fault::Stopped);
        refused.into_iter().chain(unavailable).chain(stopped).chain([NotKnown, BadRequest]).collect()
    }

    #[test]
    fn a_name_is_only_what_can_be_shown() {
        assert_eq!(Name::of("A\u{202E}B\nC\u{200B}").unwrap().text, "AB C");
        assert_eq!(Name::of("\u{200F} \t"), None);
        assert_eq!(Name::of(&"é".repeat(70)).unwrap().text.chars().count(), 64);
    }

    #[test]
    fn what_is_not_a_call() {
        for bad in [
            "{}",
            r#"{"method":"com.rougeos.Bluetooth.Watch"}"#,
            r#"{"method":"com.rougeos.Bluetooth.Forget","parameters":{"device":"a"},"more":true}"#,
            r#"{"method":"com.rougeos.Bluetooth.Forget","parameters":{"device":"a","x":1}}"#,
            r#"{"method":"org.other.Watch","more":true}"#,
        ] {
            assert_eq!(parse(bad.as_bytes()), Err(Fault::BadRequest), "{bad}");
        }
    }
}
