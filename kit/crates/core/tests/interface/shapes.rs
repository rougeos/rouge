//! What a type takes from JSON, asked of serde itself (docs/interface-number.md): a deserializer
//! that is given no input. It hands each type a made-up value, and writes down what the type asked
//! for: a struct's fields, an enum's words, a number, a text, a list.
//!
//! What it cannot see it says: a type that reads itself by hand, or one serde reads whole before
//! choosing (`untagged`, `tag`, `flatten`, `try_from`), asks for a text or for anything, and its own
//! name is on it. Such a type is **opaque**: it must have examples (`examples.rs`), which are
//! handed to it in turn and stand in the list in its place. One without examples is a failure,
//! never a gap.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use serde::de::value::StrDeserializer;
use serde::de::{self, DeserializeSeed, Deserializer, EnumAccess, MapAccess, SeqAccess, VariantAccess, Visitor};
use serde_json::Value;

#[derive(Debug)]
pub struct Problem {
    text: String,
    /// The field the type says it needs.
    missing: Option<&'static str>,
    /// Whether the place it happened at has been written down.
    is_placed: bool,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::error::Error for Problem {}

impl de::Error for Problem {
    fn custom<T: std::fmt::Display>(m: T) -> Self {
        Problem { text: m.to_string(), missing: None, is_placed: false }
    }
    fn missing_field(field: &'static str) -> Self {
        Problem { text: format!("missing field {field}"), missing: Some(field), is_placed: false }
    }
}

/// A field of a struct: what it takes, and whether it must be there.
#[derive(Clone, Debug, Default)]
pub struct Field {
    pub takes: String,
    pub must_be_there: Option<bool>,
}

#[derive(Default)]
pub struct Found {
    /// By type, then by field. An enum's variant that has fields is `Enum.variant`.
    pub structs: BTreeMap<String, BTreeMap<String, Field>>,
    /// By type, then by word: what follows the word, or an empty text.
    pub enums: BTreeMap<String, BTreeMap<String, String>>,
    /// The opaque types, with where each was met.
    pub opaque: BTreeMap<String, BTreeSet<String>>,
    /// The places no made-up value could be read at, with why.
    pub unread: BTreeMap<String, String>,
    given: BTreeMap<String, usize>,
    inside: Vec<String>,
    is_probing: bool,
    has_moved: bool,
}

type Shared = Rc<RefCell<Found>>;
/// The examples of an opaque type.
pub type Examples = BTreeMap<String, Vec<Value>>;

/// Reads `T` until nothing new is found.
pub fn find<T: de::DeserializeOwned>(found: Found, examples: &Rc<Examples>) -> Found {
    let st = Rc::new(RefCell::new(found));
    for is_probing in [false, true] {
        st.borrow_mut().is_probing = is_probing;
        // Each pass takes every enum's next word, and leaves out one field of each struct once
        // all are known. A pass that finds nothing is the last.
        for pass in 0.. {
            assert!(pass < 20_000, "the walk of {} does not end", std::any::type_name::<T>());
            st.borrow_mut().has_moved = false;
            st.borrow_mut().inside.clear();
            let ask = Ask::new(&st, examples, std::any::type_name::<T>(), "");
            if let Err(e) = T::deserialize(ask)
                && e.missing.is_none()
                && !e.is_placed
            {
                panic!("{}: {e}", std::any::type_name::<T>());
            }
            if !st.borrow().has_moved {
                break;
            }
        }
    }
    Rc::try_unwrap(st).ok().expect("one owner at the end").into_inner()
}

fn unwrapped(mut ty: &str) -> &str {
    while let Some(rest) = ["core::option::Option<", "alloc::boxed::Box<", "alloc::sync::Arc<"].iter().find_map(|w| ty.strip_prefix(w)) {
        ty = rest.strip_suffix('>').unwrap_or(rest);
    }
    ty
}

/// One request of a type for a value.
struct Ask {
    st: Shared,
    examples: Rc<Examples>,
    /// The type that asks, as the compiler names it; empty inside a newtype, where it is not known.
    ty: String,
    /// Where it stands: `Struct.field`.
    place: String,
    /// What it took, read by who made this.
    takes: Rc<RefCell<String>>,
}

impl Ask {
    fn new(st: &Shared, examples: &Rc<Examples>, ty: &str, place: &str) -> Ask {
        Ask { st: st.clone(), examples: examples.clone(), ty: ty.into(), place: place.into(), takes: Rc::default() }
    }

    fn inner(&self, ty: &str) -> Ask {
        Ask::new(&self.st, &self.examples, ty, &self.place)
    }

    /// The type's name, when it is one of ours.
    fn ours(&self) -> Option<String> {
        unwrapped(&self.ty).strip_prefix("kit_core::").map(str::to_string)
    }

    fn took(&self, what: impl Into<String>) {
        *self.takes.borrow_mut() = what.into();
    }

    /// Writes down an opaque type and gives its next example.
    fn example(&self, key: String) -> Result<Value, Problem> {
        self.took(format!("as {key}"));
        let mut st = self.st.borrow_mut();
        st.opaque.entry(key.clone()).or_default().insert(self.place.clone());
        let Some(list) = self.examples.get(&key).filter(|l| !l.is_empty()) else {
            return Err(de::Error::custom(format!("{key} reads itself and has no examples")));
        };
        let n = st.given.entry(key.clone()).or_insert(0);
        let v = list[*n % list.len()].clone();
        *n += 1;
        if *n <= list.len() {
            st.has_moved = true;
        }
        Ok(v)
    }
}

/// A plain value: written down, unless it is a type of ours that asks for it.
macro_rules! plain {
    ($($ask:ident $visit:ident $value:expr, $name:literal;)*) => { $(
        fn $ask<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Problem> {
            if let Some(ty) = self.ours() {
                return self.example(ty)?.$ask(visitor).map_err(de::Error::custom);
            }
            self.took($name);
            visitor.$visit($value)
        }
    )* };
}

impl<'de> Deserializer<'de> for Ask {
    type Error = Problem;

    plain! {
        deserialize_bool visit_bool false, "bool";
        deserialize_i8 visit_i8 1, "i8";
        deserialize_i16 visit_i16 1, "i16";
        deserialize_i32 visit_i32 1, "i32";
        deserialize_i64 visit_i64 1, "i64";
        deserialize_u8 visit_u8 1, "u8";
        deserialize_u16 visit_u16 1, "u16";
        deserialize_u32 visit_u32 1, "u32";
        deserialize_u64 visit_u64 1, "u64";
        deserialize_f32 visit_f32 1.0, "number";
        deserialize_f64 visit_f64 1.0, "number";
        deserialize_str visit_str "", "text";
        deserialize_string visit_str "", "text";
    }

    /// Anything: a type that is read whole first, or JSON kept as it is. Never guessed at.
    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Problem> {
        let key = self.ours().unwrap_or_else(|| self.place.clone());
        self.example(key)?.deserialize_any(visitor).map_err(de::Error::custom)
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Problem> {
        let ty = unwrapped(&self.ty).to_string();
        let own = self.ours();
        if let Some(own) = own.filter(|t| self.st.borrow().inside.contains(t)) {
            // A style inside a style: known already.
            self.took(format!("{own} or null"));
            return visitor.visit_none();
        }
        let inner = self.inner(&ty);
        let takes = inner.takes.clone();
        let r = visitor.visit_some(inner);
        self.took(format!("{} or null", takes.borrow()));
        r
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(self, _: &'static str, visitor: V) -> Result<V::Value, Problem> {
        let inner = self.inner("");
        let takes = inner.takes.clone();
        let r = visitor.visit_newtype_struct(inner);
        self.took(takes.borrow().clone());
        r
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Problem> {
        if let Some(ty) = self.ours() {
            return self.example(ty)?.deserialize_seq(visitor).map_err(de::Error::custom);
        }
        // A list of what this is inside of holds none: it is known already.
        let of = self.ty.split_once('<').map(|(_, t)| t.trim_end_matches('>')).and_then(|t| t.strip_prefix("kit_core::"));
        if let Some(own) = of.filter(|t| self.st.borrow().inside.iter().any(|i| i == t)) {
            self.took(format!("list of {own}"));
            return visitor.visit_seq(Items { ask: self, left: 0, takes: Rc::default() });
        }
        let (out, takes) = (self.takes.clone(), Rc::<RefCell<Vec<String>>>::default());
        let r = visitor.visit_seq(Items { ask: self, left: 1, takes: takes.clone() });
        *out.borrow_mut() = format!("list of {}", takes.borrow().join(", "));
        r
    }

    fn deserialize_tuple<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, Problem> {
        if let Some(ty) = self.ours() {
            return self.example(ty)?.deserialize_tuple(len, visitor).map_err(de::Error::custom);
        }
        let (out, takes) = (self.takes.clone(), Rc::<RefCell<Vec<String>>>::default());
        let r = visitor.visit_seq(Items { ask: self, left: len, takes: takes.clone() });
        *out.borrow_mut() = format!("[{}]", takes.borrow().join(", "));
        r
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(self, _: &'static str, len: usize, visitor: V) -> Result<V::Value, Problem> {
        let (out, takes) = (self.takes.clone(), Rc::<RefCell<Vec<String>>>::default());
        let r = visitor.visit_seq(Items { ask: self, left: len, takes: takes.clone() });
        *out.borrow_mut() = format!("[{}]", takes.borrow().join(", "));
        r
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Problem> {
        // A struct of ours with `flatten` asks for a map: its names are hidden.
        if let Some(ty) = self.ours() {
            return self.example(ty)?.deserialize_map(visitor).map_err(de::Error::custom);
        }
        let (out, takes) = (self.takes.clone(), Rc::<RefCell<Vec<String>>>::default());
        let r = visitor.visit_map(Entry { ask: self, left: 1, takes: takes.clone() });
        *out.borrow_mut() = format!("map of {}", takes.borrow().join(", "));
        r
    }

    fn deserialize_struct<V: Visitor<'de>>(self, name: &'static str, fields: &'static [&'static str], visitor: V) -> Result<V::Value, Problem> {
        let ty = self.ours().unwrap_or_else(|| name.into());
        self.took(&*ty);
        read_struct(&self, &ty, fields, visitor)
    }

    fn deserialize_enum<V: Visitor<'de>>(self, name: &'static str, words: &'static [&'static str], visitor: V) -> Result<V::Value, Problem> {
        let ty = self.ours().unwrap_or_else(|| name.into());
        self.took(&*ty);
        let word = {
            let mut st = self.st.borrow_mut();
            let known = st.enums.entry(ty.clone()).or_default();
            let next = words.iter().find(|w| !known.contains_key(**w)).copied();
            if let Some(w) = next {
                known.insert(w.into(), String::new());
                st.has_moved = true;
            }
            // Then a word whose fields are not all tried, then the first that can be read.
            let open = |w: &&&str| st.structs.get(&format!("{ty}.{w}")).is_some_and(|f| f.values().any(|f| f.must_be_there.is_none()));
            let can = |w: &&&str| !st.unread.contains_key(&format!("{ty}.{w}"));
            next.or_else(|| words.iter().filter(can).find(open).copied()).or_else(|| words.iter().find(can).copied()).unwrap_or(words[0])
        };
        let place = format!("{ty}.{word}");
        let r = visitor.visit_enum(Word { ask: Ask::new(&self.st, &self.examples, "", &place), ty, word });
        placed(&self.st, &place, r)
    }

    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Problem> {
        self.took("null");
        visitor.visit_unit()
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(self, _: &'static str, visitor: V) -> Result<V::Value, Problem> {
        self.deserialize_unit(visitor)
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Problem> {
        visitor.visit_unit()
    }

    serde::forward_to_deserialize_any! { i128 u128 char bytes byte_buf identifier }
}

/// Writes down where a value could not be read, at the innermost place only.
fn placed<T>(st: &Shared, place: &str, r: Result<T, Problem>) -> Result<T, Problem> {
    r.map_err(|mut e| {
        if !e.is_placed && e.missing.is_none() {
            let mut st = st.borrow_mut();
            st.unread.insert(place.into(), e.text.clone());
            st.has_moved = true;
            e.is_placed = true;
        }
        e
    })
}

fn read_struct<'de, V: Visitor<'de>>(ask: &Ask, ty: &str, fields: &'static [&'static str], visitor: V) -> Result<V::Value, Problem> {
    let (left, left_out) = {
        let mut st = ask.st.borrow_mut();
        if !st.structs.contains_key(ty) {
            let all = fields.iter().map(|f| (f.to_string(), Field::default())).collect();
            st.structs.insert(ty.into(), all);
            st.has_moved = true;
        }
        st.inside.push(ty.into());
        let readable: Vec<_> = fields.iter().copied().filter(|f| !st.unread.contains_key(&format!("{ty}.{f}"))).collect();
        let left_out = if st.is_probing { readable.iter().copied().find(|f| st.structs[ty][*f].must_be_there.is_none()) } else { None };
        (readable.into_iter().filter(|f| Some(*f) != left_out).collect::<Vec<_>>(), left_out)
    };
    let r = visitor.visit_map(Fields { ask, ty, left, now: "" });
    let mut st = ask.st.borrow_mut();
    st.inside.pop();
    if let Some(f) = left_out {
        let must = match &r {
            Ok(_) => Some(false),
            Err(e) if e.missing == Some(f) && !e.is_placed => Some(true),
            Err(_) => None,
        };
        if must.is_some() {
            st.structs.get_mut(ty).unwrap().get_mut(f).unwrap().must_be_there = must;
            st.has_moved = true;
        }
    }
    drop(st);
    r.map_err(|mut e| {
        if !e.is_placed && e.missing.is_some() {
            if left_out == e.missing {
                // Left out on purpose, and now known to be needed: this pass ends here.
                e.is_placed = true;
            } else {
                // It lacks a field that could not be read: its own place is then unread too.
                e.missing = None;
            }
        }
        e
    })
}

struct Fields<'a> {
    ask: &'a Ask,
    ty: &'a str,
    left: Vec<&'static str>,
    now: &'static str,
}

impl<'de> MapAccess<'de> for Fields<'_> {
    type Error = Problem;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, Problem> {
        if self.left.is_empty() {
            return Ok(None);
        }
        self.now = self.left.remove(0);
        seed.deserialize(StrDeserializer::new(self.now)).map(Some)
    }

    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<S::Value, Problem> {
        let place = format!("{}.{}", self.ty, self.now);
        let ask = Ask::new(&self.ask.st, &self.ask.examples, std::any::type_name::<S::Value>(), &place);
        let takes = ask.takes.clone();
        let r = placed(&self.ask.st, &place, seed.deserialize(ask));
        if !takes.borrow().is_empty() {
            let mut st = self.ask.st.borrow_mut();
            st.structs.get_mut(self.ty).unwrap().get_mut(self.now).unwrap().takes = takes.borrow().clone();
        }
        r
    }
}

/// A list's items, one of each.
struct Items {
    ask: Ask,
    left: usize,
    takes: Rc<RefCell<Vec<String>>>,
}

impl<'de> SeqAccess<'de> for Items {
    type Error = Problem;

    fn next_element_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<Option<S::Value>, Problem> {
        if self.left == 0 {
            return Ok(None);
        }
        self.left -= 1;
        let ask = self.ask.inner(std::any::type_name::<S::Value>());
        let takes = ask.takes.clone();
        let r = seed.deserialize(ask);
        self.takes.borrow_mut().push(takes.borrow().clone());
        r.map(Some)
    }
}

/// A map's one entry.
struct Entry {
    ask: Ask,
    left: usize,
    takes: Rc<RefCell<Vec<String>>>,
}

impl<'de> MapAccess<'de> for Entry {
    type Error = Problem;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, Problem> {
        if self.left == 0 {
            return Ok(None);
        }
        self.left -= 1;
        seed.deserialize(StrDeserializer::new("name")).map(Some)
    }

    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<S::Value, Problem> {
        let ask = self.ask.inner(std::any::type_name::<S::Value>());
        let takes = ask.takes.clone();
        let r = seed.deserialize(ask);
        self.takes.borrow_mut().push(takes.borrow().clone());
        r
    }
}

struct Word {
    ask: Ask,
    ty: String,
    word: &'static str,
}

impl Word {
    fn holds(&self, what: &str) {
        self.ask.st.borrow_mut().enums.get_mut(&self.ty).unwrap().insert(self.word.into(), what.into());
    }
}

impl<'de> EnumAccess<'de> for Word {
    type Error = Problem;
    type Variant = Word;

    fn variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<(S::Value, Word), Problem> {
        let v = seed.deserialize(StrDeserializer::<Problem>::new(self.word))?;
        Ok((v, self))
    }
}

impl<'de> VariantAccess<'de> for Word {
    type Error = Problem;

    fn unit_variant(self) -> Result<(), Problem> {
        Ok(())
    }

    fn newtype_variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<S::Value, Problem> {
        let ask = self.ask.inner(std::any::type_name::<S::Value>());
        let takes = ask.takes.clone();
        let r = seed.deserialize(ask);
        self.holds(&takes.borrow());
        r
    }

    fn tuple_variant<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, Problem> {
        let takes = Rc::<RefCell<Vec<String>>>::default();
        let r = visitor.visit_seq(Items { ask: self.ask.inner(""), left: len, takes: takes.clone() });
        self.holds(&format!("[{}]", takes.borrow().join(", ")));
        r
    }

    fn struct_variant<V: Visitor<'de>>(self, fields: &'static [&'static str], visitor: V) -> Result<V::Value, Problem> {
        let ty = format!("{}.{}", self.ty, self.word);
        self.holds(&ty);
        read_struct(&self.ask, &ty, fields, visitor)
    }
}
