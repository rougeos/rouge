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

#[derive(Debug, PartialEq, Eq)]
pub enum Call {
    SignOut,
    Stop { how: How, even_with_others: bool },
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

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Parameters {
    #[serde(rename = "evenWithOthers")]
    even_with_others: Option<bool>,
}

/// The call in `b`, or the answer to what is not one.
pub fn parse(b: &[u8]) -> Result<Call, Answer> {
    let Object(raw) = serde_json::from_slice::<Object<Raw>>(b).map_err(|_| Answer::BadRequest {})?;
    let call = match (raw.method.as_str(), raw.parameters.0.even_with_others) {
        ("com.rougeos.Leave.SignOut", None) => Call::SignOut,
        ("com.rougeos.Leave.Restart", Some(even_with_others)) => Call::Stop { how: How::Restart, even_with_others },
        ("com.rougeos.Leave.ShutDown", Some(even_with_others)) => Call::Stop { how: How::ShutDown, even_with_others },
        ("com.rougeos.Leave.SignOut" | "com.rougeos.Leave.Restart" | "com.rougeos.Leave.ShutDown", _) => return Err(Answer::BadRequest {}),
        _ => return Err(Answer::NoSuchMethod {}),
    };
    // There can be a second reply, and Varlink sends one only to a caller
    // that asked for more.
    if raw.more { Ok(call) } else { Err(Answer::ExpectedMore {}) }
}

/// What keeps the computer from stopping: who holds it and why, in their own
/// words, cleaned (`rule::clean`).
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub who: String,
    pub why: String,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub lines: Vec<Line>,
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
}

/// The one reply after which the call stays open.
pub const BEGUN: &[u8] = br#"{"parameters":{},"continues":true}"#;

/// The last reply. When all goes well there is none: the caller ends with
/// its session.
#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(tag = "error", content = "parameters")]
pub enum Answer {
    #[serde(rename = "com.rougeos.Leave.Held")]
    Held { lines: Vec<Line> },
    #[serde(rename = "com.rougeos.Leave.OthersSignedIn")]
    OthersSignedIn {
        people: Vec<Person>,
        /// How many more there are than are in `people`.
        more: usize,
    },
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
        let restart = |s: &str| parse(format!(r#"{{"method":"com.rougeos.Leave.Restart",{s}}}"#).as_bytes());
        assert_eq!(restart(r#""parameters":{"evenWithOthers":true},"more":true"#), Ok(Call::Stop { how: How::Restart, even_with_others: true }));
        assert_eq!(parse(br#"{"method":"com.rougeos.Leave.SignOut","more":true}"#), Ok(Call::SignOut));
        assert_eq!(parse(br#"{"method":"com.rougeos.Leave.SignOut","parameters":{},"more":true}"#), Ok(Call::SignOut));
        for bad in [
            r#""more":true"#,
            r#""parameters":{},"more":true"#,
            r#""parameters":null,"more":true"#,
            r#""parameters":[true],"more":true"#,
            r#""parameters":{"evenWithOthers":1},"more":true"#,
            r#""parameters":{"evenWithOthers":null},"more":true"#,
            r#""parameters":{"evenWithOthers":true,"evenWithOthers":false},"more":true"#,
            r#""parameters":{"evenWithOthers":true,"user":"paul"},"more":true"#,
            r#""parameters":{"evenWithOthers":true},"more":true,"oneway":true"#,
        ] {
            assert_eq!(restart(bad), Err(Answer::BadRequest {}), "{bad}");
        }
        for bad in [&b""[..], b"{}", b"[]", br#"["com.rougeos.Leave.SignOut",{},true]"#, br#"{"method":"com.rougeos.Leave.SignOut","parameters":{"evenWithOthers":true},"more":true}"#] {
            assert_eq!(parse(bad), Err(Answer::BadRequest {}));
        }
        assert_eq!(parse(br#"{"method":"com.rougeos.Leave.Sleep","more":true}"#), Err(Answer::NoSuchMethod {}));
        assert_eq!(restart(r#""parameters":{"evenWithOthers":true}"#), Err(Answer::ExpectedMore {}));
    }

    #[test]
    fn answers_are_varlink_errors() {
        assert_eq!(Answer::NotAllowed {}.bytes(), br#"{"error":"com.rougeos.Leave.NotAllowed","parameters":{}}"#);
        assert_eq!(Answer::Failed { reason: Reason::NotYet }.bytes(), br#"{"error":"com.rougeos.Leave.Failed","parameters":{"reason":"notYet"}}"#);
        let people = vec![Person { name: "marie".into(), lines: vec![Line { who: "Files".into(), why: "Copying \"a\"".into() }] }];
        assert_eq!(
            String::from_utf8(Answer::OthersSignedIn { people, more: 2 }.bytes()).unwrap(),
            r#"{"error":"com.rougeos.Leave.OthersSignedIn","parameters":{"people":[{"name":"marie","lines":[{"who":"Files","why":"Copying \"a\""}]}],"more":2}}"#
        );
    }
}
