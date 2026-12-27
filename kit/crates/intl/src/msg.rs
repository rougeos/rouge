//! A message with its values: what a program says, before anything has put it in a language. Its
//! serialized form is what crosses a process boundary (kit/docs/proposals/localization.md, 9.3):
//! the domain, the id and the values, and never the English.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

use serde::de::{Error, IgnoredAny};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::format::{format, Part};
use crate::formats::{from_iso, millis, to_iso};
use crate::language::Rules;
use crate::message::{message_id, Message};

/// A message and its values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Msg {
    domain: Cow<'static, str>,
    id: String,
    /// The English, in MF2, in the program that made the message; a message that was received has none.
    #[serde(skip)]
    english: Option<&'static str>,
    #[serde(rename = "args", default, skip_serializing_if = "BTreeMap::is_empty", deserialize_with = "known_values")]
    values: BTreeMap<String, Value>,
}

impl Msg {
    /// A message of `domain` (the service or package whose catalogs hold it), written in English
    /// as MF2: `{$name}` is a value, and a choice is written with `.match`. Its id is made from it.
    pub fn english(domain: &'static str, message: &'static str) -> Msg {
        Msg::in_context(domain, "", message)
    }

    /// The same, with a context: what tells two equal English texts apart (`"verb"` for "Open").
    pub fn in_context(domain: &'static str, context: &str, message: &'static str) -> Msg {
        let parsed = Message::parse(message);
        debug_assert!(parsed.is_ok(), "{message:?}: {}", parsed.unwrap_err());
        let id = parsed.map_or_else(|_| message_id(message, context), |m| message_id(&m.to_string(), context));
        Msg { domain: domain.into(), id, english: Some(message), values: BTreeMap::new() }
    }

    /// The message with a value: a text, a number, a list of texts, a time or a duration.
    pub fn with(mut self, name: &str, value: impl Into<Value>) -> Msg {
        self.values.insert(name.to_owned(), value.into());
        self
    }

    pub fn domain(&self) -> &str {
        &self.domain
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// The message in English, from what is compiled into the program that made it: for the
    /// journal, a console, an error before the desktop is there. It reads no file. Of a message
    /// that was received, which carries no English, its domain and id.
    pub fn in_english(&self) -> String {
        match self.parts_in_english(&Rules::english()) {
            Some(parts) => text_of(&parts),
            None => format!("{}/{}", self.domain, self.id),
        }
    }

    pub(crate) fn parts_in_english(&self, rules: &Rules) -> Option<Vec<Part>> {
        let message = self.english?;
        Some(self.parts(message, rules).unwrap_or_else(|_| vec![Part::Text(message.to_owned())]))
    }

    /// The parts of a text of this message, in the language whose rules are given.
    pub(crate) fn parts(&self, message: &str, rules: &Rules) -> Result<Vec<Part>, crate::SyntaxError> {
        Ok(format(&Message::parse(message)?, &self.values, rules))
    }
}

/// The text of a message's parts: a tag leaves its words.
pub(crate) fn text_of(parts: &[Part]) -> String {
    let texts = parts.iter().filter_map(|p| match p {
        Part::Text(text) => Some(text.as_str()),
        Part::Markup(..) => None,
    });
    texts.collect()
}

// ------------------------------------------------------------------ values

/// A value of a message. It is put in as plain text, whatever it holds.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Value {
    /// A number; a duration is one too, in seconds.
    Number(f64),
    Text(String),
    /// Texts: names, most often.
    List(Vec<String>),
    /// A moment, in milliseconds since 1970 (UTC), as JavaScript's `Date` counts.
    Time(#[serde(deserialize_with = "received_time")] i64),
}

impl Value {
    /// The value as plain text, a number as code writes it (`1204.5`, `1e+21`): what a choice by
    /// name compares, and `:string` shows.
    pub(crate) fn as_text(&self) -> Cow<'_, str> {
        match self {
            Value::Text(text) => text.into(),
            Value::List(texts) => texts.join(", ").into(),
            Value::Time(ms) => to_iso(*ms).into(),
            // The same text as JavaScript's String(n), so that both sides choose the same.
            Value::Number(n) if *n == 0.0 => "0".into(),
            Value::Number(n) if n.is_infinite() => if *n < 0.0 { "-Infinity" } else { "Infinity" }.into(),
            Value::Number(n) if n.is_nan() || (1e-6..1e21).contains(&n.abs()) => n.to_string().into(),
            Value::Number(n) if n.abs() < 1.0 => format!("{n:e}").into(),
            Value::Number(n) => format!("{n:e}").replace('e', "e+").into(),
        }
    }
}

/// Whole numbers without a point (`3`, not `3.0`), as every reader of JSON writes them, and a time
/// as `{"time": "2026-12-18T14:05:00Z"}`.
impl Serialize for Value {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        const LARGEST_WHOLE: f64 = 9_007_199_254_740_991.0;
        match self {
            Value::Text(text) => serializer.serialize_str(text),
            Value::List(texts) => texts.serialize(serializer),
            Value::Time(ms) => {
                let mut map = serializer.serialize_map(Some(1))?;
                map.serialize_entry("time", &to_iso(*ms))?;
                map.end()
            }
            Value::Number(n) if n.fract() == 0.0 && n.abs() <= LARGEST_WHOLE => serializer.serialize_i64(*n as i64),
            Value::Number(n) => serializer.serialize_f64(*n),
        }
    }
}

fn received_time<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
    #[derive(Deserialize)]
    struct Received {
        time: String,
    }
    from_iso(&Received::deserialize(deserializer)?.time).ok_or_else(|| D::Error::custom("not a time"))
}

/// The values of a received message. One of a kind this version does not know (a newer sender's)
/// is left out, and shows as a value that is missing does.
fn known_values<'de, D: Deserializer<'de>>(deserializer: D) -> Result<BTreeMap<String, Value>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Given {
        Known(Value),
        Unknown(IgnoredAny),
    }
    let given = BTreeMap::<String, Given>::deserialize(deserializer)?;
    let known = given.into_iter().filter_map(|(name, value)| match value {
        Given::Known(value) => Some((name, value)),
        Given::Unknown(_) => None,
    });
    Ok(known.collect())
}

impl From<&str> for Value {
    fn from(text: &str) -> Value {
        Value::Text(text.to_owned())
    }
}

impl From<String> for Value {
    fn from(text: String) -> Value {
        Value::Text(text)
    }
}

impl<T: Into<String>> From<Vec<T>> for Value {
    fn from(texts: Vec<T>) -> Value {
        Value::List(texts.into_iter().map(Into::into).collect())
    }
}

impl From<SystemTime> for Value {
    fn from(time: SystemTime) -> Value {
        Value::Time(millis(time))
    }
}

impl From<Duration> for Value {
    fn from(duration: Duration) -> Value {
        Value::Number(duration.as_secs_f64())
    }
}

macro_rules! from_number {
    ($($kind:ty)*) => {$(
        impl From<$kind> for Value {
            fn from(n: $kind) -> Value {
                Value::Number(n as f64)
            }
        }
    )*};
}
from_number!(i8 i16 i32 i64 isize u8 u16 u32 u64 usize f32 f64);
