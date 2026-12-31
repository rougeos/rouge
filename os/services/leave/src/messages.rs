//! What a caller sends and what it is answered, as types.

use serde::de::value::MapAccessDeserializer;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::marker::PhantomData;

/// The longest call; a real one is under 150 bytes.
pub const CALL_MAX: usize = 4096;

/// How the computer is to stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    Restart,
    ShutDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    SignOut,
    Stop(How),
}

/// A `T` written as an object and as nothing else: serde's derived readers
/// also take a struct written as an array, which Varlink does not.
#[derive(Default)]
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for V<T> {
            type Value = Object<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, a: A) -> Result<Object<T>, A::Error> {
                T::deserialize(MapAccessDeserializer::new(a)).map(Object)
            }
        }
        d.deserialize_map(V(PhantomData))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    method: String,
    #[serde(default)]
    parameters: Object<Parameters>,
    #[serde(default)]
    more: bool,
}

/// `Prepare` has one, and no other call has any.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Parameters {
    #[serde(default, deserialize_with = "text")]
    what: Option<String>,
}

/// A text; `null` is none.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

const PREPARE: &str = "com.rougeos.Leave.Prepare";

/// The call in `b` and whether it is only to be prepared, or the answer to
/// what is not one.
pub fn parse(b: &[u8]) -> Result<(Call, bool), Answer> {
    let Object(raw) = serde_json::from_slice::<Object<Raw>>(b).map_err(|_| Answer::BadRequest {})?;
    let call = match (raw.method.as_str(), raw.parameters.0.what.as_deref()) {
        ("com.rougeos.Leave.SignOut", None) | (PREPARE, Some("signOut")) => Call::SignOut,
        ("com.rougeos.Leave.Restart", None) | (PREPARE, Some("restart")) => Call::Stop(How::Restart),
        ("com.rougeos.Leave.ShutDown", None) | (PREPARE, Some("shutDown")) => Call::Stop(How::ShutDown),
        (PREPARE, _) | (_, Some(_)) => return Err(Answer::BadRequest {}),
        _ => return Err(Answer::NoSuchMethod {}),
    };
    // There can be a second reply, and Varlink sends one only to a caller
    // that asked for more.
    if raw.more { Ok((call, raw.method == PREPARE)) } else { Err(Answer::ExpectedMore {}) }
}

/// What the system has to finish first: which program and why, in its own
/// words, cleaned (`rule::clean`).
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub who: String,
    pub why: String,
}

/// Why it did not work. The desktop has the words; the journal has the cause.
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    /// The login service did not say what this has to know first. Nothing
    /// was begun.
    Unknown,
    /// The login service or systemd refused. Nothing was begun.
    Refused,
    /// The sign-out ended with an error.
    SignOutFailed,
    /// The sign-out ended well, and the caller is still there.
    StillSignedIn,
    /// The login service took the restart back.
    TakenBack,
    /// It has not happened in its time, and still may.
    NotYet,
    /// No administrator could be asked just now. Nothing was begun.
    Busy,
}

/// Why there was no yes, in the account service's words (com.rougeos.Question).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    Declined,
    Locked,
    Sleep,
    Behind,
    Time,
    Failed,
}

/// The reply to `Prepare` while an administrator is asked: another one follows.
pub const ASKING: &[u8] = br#"{"parameters":{"state":"asking"},"continues":true}"#;

/// The one reply to a call itself after which it stays open. It names its state,
/// so that another one can be added before it: a caller covers the screen at
/// `begun` and at nothing else.
pub const BEGUN: &[u8] = br#"{"parameters":{"state":"begun"},"continues":true}"#;

/// The reply to `Prepare` when what it names may happen now. The call itself
/// may follow on the same connection.
pub const READY: &[u8] = br#"{"parameters":{"state":"ready"}}"#;

/// The last reply. When all goes well there is none: the caller ends with
/// its session.
#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(tag = "error", content = "parameters")]
pub enum Answer {
    #[serde(rename = "com.rougeos.Leave.Held")]
    Held { lines: Vec<Line> },
    /// Others are signed in, so it takes an administrator (D422), and none can be
    /// asked here. Nothing was begun, and nothing in a call changes that.
    #[serde(rename = "com.rougeos.Leave.AdministratorNeeded")]
    AdministratorNeeded {
        /// Their account names, and nothing of what they do.
        people: Vec<String>,
        /// How many more there are than are in `people`.
        more: usize,
        /// All of them, by number, for the question. Not said.
        #[serde(skip)]
        all: Vec<u32>,
    },
    /// An administrator was asked, and gave no yes. Nothing was begun.
    #[serde(rename = "com.rougeos.Leave.Declined")]
    Declined { how: Why },
    #[serde(rename = "com.rougeos.Leave.Failed")]
    Failed { reason: Reason },
    #[serde(rename = "com.rougeos.Leave.NotAllowed")]
    NotAllowed {},
    #[serde(rename = "com.rougeos.Leave.BadRequest")]
    BadRequest {},
    #[serde(rename = "org.varlink.service.MethodNotFound")]
    NoSuchMethod {},
    #[serde(rename = "org.varlink.service.ExpectedMore")]
    ExpectedMore {},
}

impl Answer {
    pub fn bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("strings and lists")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_are_read_strictly() {
        for (method, call) in [("SignOut", Call::SignOut), ("Restart", Call::Stop(How::Restart)), ("ShutDown", Call::Stop(How::ShutDown))] {
            let with = |s: &str| parse(format!(r#"{{"method":"com.rougeos.Leave.{method}"{s}}}"#).as_bytes());
            assert_eq!(with(r#","more":true"#), Ok((call, false)));
            assert!(with(r#","parameters":{},"more":true"#).is_ok());
            assert_eq!(with(r#","parameters":{}"#), Err(Answer::ExpectedMore {}));
            // No parameter goes past the others who are signed in, the one
            // that once did included.
            for bad in [
                r#","parameters":null,"more":true"#,
                r#","parameters":[],"more":true"#,
                r#","parameters":{"evenWithOthers":true},"more":true"#,
                r#","parameters":{"evenWithOthers":false},"more":true"#,
                r#","parameters":{"user":"paul"},"more":true"#,
                r#","parameters":{"what":"restart"},"more":true"#,
                r#","parameters":{"what":null},"more":true"#,
                r#","more":true,"oneway":true"#,
                r#","more":true,"evenWithOthers":true"#,
                r#","more":true,"more":true"#,
            ] {
                assert_eq!(with(bad), Err(Answer::BadRequest {}), "{method} {bad}");
            }
        }
        for bad in [&b""[..], b"{}", b"[]", br#"["com.rougeos.Leave.SignOut",{},true]"#] {
            assert_eq!(parse(bad), Err(Answer::BadRequest {}));
        }
        assert_eq!(parse(br#"{"method":"com.rougeos.Leave.Sleep","more":true}"#), Err(Answer::NoSuchMethod {}));
    }

    #[test]
    fn what_is_prepared_is_named() {
        let with = |s: &str| parse(format!(r#"{{"method":"com.rougeos.Leave.Prepare"{s}}}"#).as_bytes());
        for (what, call) in [("signOut", Call::SignOut), ("restart", Call::Stop(How::Restart)), ("shutDown", Call::Stop(How::ShutDown))] {
            assert_eq!(with(&format!(r#","parameters":{{"what":"{what}"}},"more":true"#)), Ok((call, true)));
            assert_eq!(with(&format!(r#","parameters":{{"what":"{what}"}}"#)), Err(Answer::ExpectedMore {}));
        }
        for bad in ["", r#","parameters":{}"#, r#","parameters":["restart"]"#] {
            assert_eq!(with(&format!(r#"{bad},"more":true"#)), Err(Answer::BadRequest {}), "{bad}");
        }
        for bad in ["null", "\"Restart\"", "\"\"", "[\"restart\"]", "{\"restart\":null}", "\"restart\",\"seconds\":9", "\"restart\",\"what\":\"restart\""] {
            assert_eq!(with(&format!(r#","parameters":{{"what":{bad}}},"more":true"#)), Err(Answer::BadRequest {}), "{bad}");
        }
    }

    #[test]
    fn answers_are_varlink_errors() {
        assert_eq!(Answer::NotAllowed {}.bytes(), br#"{"error":"com.rougeos.Leave.NotAllowed","parameters":{}}"#);
        assert_eq!(Answer::Failed { reason: Reason::NotYet }.bytes(), br#"{"error":"com.rougeos.Leave.Failed","parameters":{"reason":"notYet"}}"#);
        assert_eq!(
            String::from_utf8(Answer::AdministratorNeeded { people: vec!["marie".into(), "jo".into()], more: 2, all: vec![1001] }.bytes()).unwrap(),
            r#"{"error":"com.rougeos.Leave.AdministratorNeeded","parameters":{"people":["marie","jo"],"more":2}}"#
        );
        assert_eq!(
            String::from_utf8(Answer::Held { lines: vec![Line { who: "fwupd".into(), why: "Writing \"a\"".into() }] }.bytes()).unwrap(),
            r#"{"error":"com.rougeos.Leave.Held","parameters":{"lines":[{"who":"fwupd","why":"Writing \"a\""}]}}"#
        );
    }
}
