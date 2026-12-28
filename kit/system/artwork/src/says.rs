//! What a player says of itself, read by the types that are asked for.
//!
//! A player may send a value of any type for any property. Of each name that is asked for, a value of
//! a type that the interface has for one of them is read; of any other type its signature alone is
//! kept, which is no text, no number and no list to who asks; and any other name is passed over.
use std::collections::HashMap;
use std::fmt;

use zbus::export::serde::de::{Deserialize, DeserializeSeed, Deserializer, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};
use zbus::zvariant::{ObjectPath, OwnedValue, Signature, Type, Value};

use crate::song::Metadata;

/// What is asked of a player's own interface.
pub const PROPERTIES: &[&str] = &["PlaybackStatus", SONG, "Rate", "Position", "CanControl", "CanPlay", "CanPause", "CanGoNext", "CanGoPrevious", "CanSeek"];
/// The one of them that has names of its own, and what is asked of those.
const SONG: &str = "Metadata";
const OF_A_SONG: &[&str] = &["mpris:trackid", "mpris:length", "mpris:artUrl", "xesam:title", "xesam:artist", "xesam:album", "xesam:url"];

/// The most texts kept of a list. The rest are passed over.
const MAX_LIST: usize = 256;

/// The player's properties, those of `PROPERTIES` that are there.
#[derive(Debug)]
pub struct Properties(pub HashMap<String, OwnedValue>);

/// The property `Metadata` alone; none of a player that sends something else for it.
pub struct Song(pub Option<Metadata>);

/// The first texts of a list.
#[derive(Debug)]
pub struct Texts<'a>(pub Vec<&'a str>);

impl Type for Properties {
    const SIGNATURE: &'static Signature = <HashMap<&str, Value<'_>>>::SIGNATURE;
}

impl Type for Song {
    const SIGNATURE: &'static Signature = &Signature::Variant;
}

impl Type for Texts<'_> {
    const SIGNATURE: &'static Signature = <Vec<&str>>::SIGNATURE;
}

impl<'de> Deserialize<'de> for Properties {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Names(PROPERTIES).deserialize(deserializer).map(Properties)
    }
}

impl<'de> Deserialize<'de> for Song {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Named(SONG).deserialize(deserializer)?;
        Ok(Song(Metadata::try_from(value).ok()))
    }
}

impl<'de> Deserialize<'de> for Texts<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_seq(ListVisitor)
    }
}

struct ListVisitor;

impl<'de> Visitor<'de> for ListVisitor {
    type Value = Texts<'de>;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a list of texts")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<Self::Value, A::Error> {
        let mut texts = Vec::new();
        while let Some(text) = list.next_element::<&str>()? {
            if texts.len() < MAX_LIST {
                texts.push(text);
            }
        }
        Ok(Texts(texts))
    }
}

/// A dictionary of values by their names, of which these are read.
struct Names(&'static [&'static str]);

impl<'de> DeserializeSeed<'de> for Names {
    type Value = HashMap<String, OwnedValue>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for Names {
    type Value = HashMap<String, OwnedValue>;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("values by their names")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut values = HashMap::new();
        while let Some(name) = map.next_key::<&str>()? {
            match self.0.iter().find(|asked| **asked == name) {
                Some(asked) => drop(values.insert(asked.to_string(), map.next_value_seed(Named(asked))?)),
                None => drop(map.next_value::<IgnoredAny>()?),
            }
        }
        Ok(values)
    }
}

/// The value of a name.
struct Named(&'static str);

impl<'de> DeserializeSeed<'de> for Named {
    type Value = OwnedValue;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<OwnedValue, D::Error> {
        deserializer.deserialize_struct("Variant", &["signature", "value"], self)
    }
}

impl<'de> Visitor<'de> for Named {
    type Value = OwnedValue;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a value")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut parts: A) -> Result<OwnedValue, A::Error> {
        fn of<'de, T: Deserialize<'de> + Into<Value<'de>>, A: SeqAccess<'de>>(parts: &mut A) -> Result<Option<Value<'de>>, A::Error> {
            Ok(parts.next_element::<T>()?.map(Into::into))
        }
        let signature: Signature = parts.next_element()?.ok_or_else(|| A::Error::missing_field("signature"))?;
        let value = match &signature {
            Signature::Str => of::<&str, A>(&mut parts)?,
            Signature::ObjectPath => of::<ObjectPath<'_>, A>(&mut parts)?,
            Signature::Bool => of::<bool, A>(&mut parts)?,
            Signature::U8 => of::<u8, A>(&mut parts)?,
            Signature::I16 => of::<i16, A>(&mut parts)?,
            Signature::U16 => of::<u16, A>(&mut parts)?,
            Signature::I32 => of::<i32, A>(&mut parts)?,
            Signature::U32 => of::<u32, A>(&mut parts)?,
            Signature::I64 => of::<i64, A>(&mut parts)?,
            Signature::U64 => of::<u64, A>(&mut parts)?,
            Signature::F64 => of::<f64, A>(&mut parts)?,
            // A value in a value: the same, but for a song.
            Signature::Variant => parts.next_element_seed(Named(""))?.map(|inner| Value::Value(Box::new(inner.into()))),
            list if list == Texts::SIGNATURE => parts.next_element::<Texts<'_>>()?.map(|Texts(texts)| Value::from(texts)),
            song if self.0 == SONG && song == Properties::SIGNATURE => parts.next_element_seed(Names(OF_A_SONG))?.map(Value::from),
            _ => parts.next_element::<IgnoredAny>()?.map(|_| Value::Signature(signature.clone())),
        };
        OwnedValue::try_from(value.ok_or_else(|| A::Error::missing_field("value"))?).map_err(A::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::message::{Body, Message};

    fn body(value: &(impl zbus::export::serde::Serialize + zbus::zvariant::DynamicType)) -> Body {
        Message::method_call("/a", "B").unwrap().build(value).unwrap().body()
    }

    fn song(entries: Vec<(&str, Value<'_>)>) -> Metadata {
        body(&Value::from(HashMap::<&str, Value<'_>>::from_iter(entries))).deserialize::<Song>().unwrap().0.unwrap()
    }

    #[test]
    fn what_is_asked_for_is_read_as_it_was_sent() {
        let path = || Value::from(ObjectPath::try_from("/track/1").unwrap());
        let sent = |values: &[(&'static str, fn() -> Value<'static>)]| values.iter().map(|(name, value)| (*name, value())).collect::<HashMap<_, _>>();
        let own: [(&'static str, fn() -> Value<'static>); 6] =
            [("PlaybackStatus", || "Playing".into()), ("Rate", || 1.5f64.into()), ("Position", || (-7i64).into()), ("CanPlay", || true.into()), ("CanSeek", || 9u8.into()), ("CanPause", || Value::Value(Box::new(3u16.into())))];
        let mut all = sent(&own);
        all.insert("Metadata", HashMap::from([("mpris:trackid", path()), ("xesam:artist", vec!["One", "Two"].into()), ("mpris:length", 5u32.into())]).into());
        let Properties(read) = body(&all).deserialize().unwrap();
        assert_eq!(read.len(), 7);
        for (name, value) in own {
            assert_eq!(*read[name], value(), "{name}");
        }
        let metadata = Metadata::try_from(read["Metadata"].try_clone().unwrap()).unwrap();
        assert_eq!((metadata.len(), &*metadata["mpris:trackid"], &*metadata["mpris:length"]), (3, &path(), &Value::from(5u32)));
        assert_eq!(*metadata["xesam:artist"], Value::from(vec!["One", "Two"]));
    }

    #[test]
    fn of_another_type_its_signature_is_kept_and_what_follows_is_read() {
        let nested = HashMap::from([("xesam:title", Value::from("inside"))]);
        let read = song(vec![
            ("xesam:title", vec![7u8; 9].into()),
            ("xesam:album", nested.into()),
            ("mpris:artUrl", zbus::zvariant::Structure::from((1u8, "a")).into()),
            ("xesam:url", vec![Value::from("a"), Value::from(2u8)].into()),
            ("xesam:artist", "Alone".into()),
        ]);
        let signature = |text: &str| Value::Signature(Signature::try_from(text).unwrap());
        for (name, kept) in [("xesam:title", signature("ay")), ("xesam:album", signature("a{sv}")), ("mpris:artUrl", signature("(ys)")), ("xesam:url", signature("av")), ("xesam:artist", "Alone".into())] {
            assert_eq!(*read[name], kept, "{name}");
        }
    }

    #[test]
    fn what_is_not_asked_for_is_passed_over() {
        let read = song(vec![("xesam:comment", vec![7u8; 9].into()), ("xesam:title", "A".into()), ("Metadata", "B".into())]);
        assert_eq!((read.len(), &*read["xesam:title"]), (1, &Value::from("A")));
        assert!(body(&Value::from("a text")).deserialize::<Song>().unwrap().0.is_none());
        assert!(body(&vec!["a"]).deserialize::<Properties>().is_err());
    }

    #[test]
    fn a_list_has_an_end() {
        let texts: Vec<String> = (0..MAX_LIST + 9).map(|n| n.to_string()).collect();
        let read = song(vec![("xesam:artist", texts.clone().into()), ("xesam:title", "after it".into())]);
        assert_eq!(*read["xesam:artist"], Value::from(texts[..MAX_LIST].to_vec()));
        assert_eq!(*read["xesam:title"], Value::from("after it"));
    }
}
