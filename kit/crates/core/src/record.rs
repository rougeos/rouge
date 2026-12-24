//! A template list's record as the core keeps it (`docs/lists.md`, "What a record weighs"): there are
//! as many as rows, and nearly all of a list has the same fields. As JSON objects each held its fields'
//! names and a map of its own, 3.4 KB for a file whose record is 235 bytes of text (T1145).
//!
//! Here an object is its values in a row and a pointer to its [`Shape`], the names, which every
//! object with the same names shares. A batch's text is read straight into this form, with no JSON
//! object between, and an expression points into it. A record is never changed once it is a list's.

use std::fmt;
use std::sync::Arc;

use serde::de::{DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::ser::{Serialize, SerializeMap, Serializer};
use serde_json::{Number, Value};

/// The names of an object's fields, in the order of its values: sorted.
pub type Shape = Arc<[Box<str>]>;

/// A record, or any value in one.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Record {
    #[default]
    Null,
    Bool(bool),
    Number(Number),
    Text(Box<str>),
    List(Box<[Record]>),
    Object(Box<Object>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    shape: Shape,
    values: Box<[Record]>,
}

impl Object {
    pub fn shape(&self) -> &Shape {
        &self.shape
    }
}

impl Record {
    /// The field `name` of an object; none of anything else.
    pub fn get(&self, name: &str) -> Option<&Record> {
        let Record::Object(o) = self else { return None };
        let at = o.shape.binary_search_by(|n| (**n).cmp(name)).ok()?;
        o.values.get(at)
    }

    /// The values of an object's fields; nothing of anything else.
    pub fn values(&self) -> &[Record] {
        match self {
            Record::Object(o) => &o.values,
            _ => &[],
        }
    }

    pub(crate) fn values_mut(&mut self) -> &mut [Record] {
        match self {
            Record::Object(o) => &mut o.values,
            _ => &mut [],
        }
    }

    /// The value of an object that has the field `name` and no other: how a record names a picture
    /// or a drawing.
    pub fn only(&self, name: &str) -> Option<&Record> {
        match self {
            Record::Object(o) if o.shape.len() == 1 && *o.shape[0] == *name => o.values.first(),
            _ => None,
        }
    }

    /// The number N of `{"<name>": N}`.
    pub fn number_named(&self, name: &str) -> Option<u64> {
        match self.only(name)? {
            Record::Number(n) => n.as_u64(),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Record::Number(n) => n.as_f64(),
            _ => None,
        }
    }

    pub fn to_value(&self) -> Value {
        match self {
            Record::Null => Value::Null,
            Record::Bool(b) => Value::Bool(*b),
            Record::Number(n) => Value::Number(n.clone()),
            Record::Text(s) => Value::String(s.to_string()),
            Record::List(l) => Value::Array(l.iter().map(Record::to_value).collect()),
            Record::Object(o) => Value::Object(o.shape.iter().zip(&o.values).map(|(k, v)| (k.to_string(), v.to_value())).collect()),
        }
    }
}

impl From<String> for Record {
    fn from(text: String) -> Record {
        Record::Text(text.into())
    }
}

/// One by itself, whose names are shared with no other: a template's own value, a test's record.
impl From<Value> for Record {
    fn from(value: Value) -> Record {
        ReadRecord(&mut Reader::default()).deserialize(value).unwrap_or_default()
    }
}

impl Serialize for Record {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Record::Null => s.serialize_unit(),
            Record::Bool(b) => s.serialize_bool(*b),
            Record::Number(n) => n.serialize(s),
            Record::Text(t) => s.serialize_str(t),
            Record::List(l) => s.collect_seq(l.iter()),
            Record::Object(o) => {
                let mut m = s.serialize_map(Some(o.values.len()))?;
                for (k, v) in o.shape.iter().zip(&o.values) {
                    m.serialize_entry(&**k, v)?;
                }
                m.end()
            }
        }
    }
}

/// What reads an interface's records, and remembers the names it has read: an object whose names
/// come in an order seen before costs one comparison a name and no memory for them.
///
/// The names are a tree: a step is a name after the names on the way to it, so an object's names are
/// a way from the root.
#[derive(Debug)]
pub struct Reader {
    steps: Vec<Step>,
    /// Of the objects and lists that are not at their end yet: the values read, and the steps of the
    /// objects' names.
    values: Vec<Record>,
    way: Vec<usize>,
}

#[derive(Debug, Default)]
struct Step {
    name: Box<str>,
    next: Vec<usize>,
    /// Of an object that ends here: its shape, and where in it each value read goes.
    end: Option<(Shape, Box<[usize]>)>,
}

/// More steps than this and all are forgotten: an app whose objects have names of their own each (a
/// map by file name) does not fill the memory with them. What is kept has its names either way.
const MAX_STEPS: usize = 1024;

impl Default for Reader {
    fn default() -> Reader {
        Reader { steps: vec![Step::default()], values: vec![], way: vec![] }
    }
}

impl Reader {
    /// How many names are remembered.
    pub fn len(&self) -> usize {
        self.steps.len() - 1
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn step(&mut self, from: usize, name: &str) -> usize {
        if let Some(&next) = self.steps[from].next.iter().find(|n| *self.steps[**n].name == *name) {
            return next;
        }
        let next = self.steps.len();
        self.steps.push(Step { name: name.into(), ..Step::default() });
        self.steps[from].next.push(next);
        next
    }

    /// The object whose names are those of the way from `named`, which ends at `step`, and whose
    /// values are those from `first`.
    fn object(&mut self, step: usize, named: usize, first: usize) -> Record {
        if self.steps[step].end.is_none() {
            let names: Vec<&str> = self.way[named..].iter().map(|n| &*self.steps[*n].name).collect();
            let mut sorted = names.clone();
            sorted.sort_unstable();
            sorted.dedup();
            let places = names.iter().filter_map(|n| sorted.binary_search(n).ok()).collect();
            let shape = sorted.into_iter().map(Box::from).collect();
            self.steps[step].end = Some((shape, places));
        }
        self.way.truncate(named);
        let Some((shape, places)) = &self.steps[step].end else { return Record::Null };
        let mut values = vec![Record::Null; shape.len()];
        for (value, place) in self.values.drain(first..).zip(places) {
            values[*place] = value;
        }
        Record::Object(Box::new(Object { shape: shape.clone(), values: values.into() }))
    }
}

/// Reads one value.
struct ReadRecord<'a>(&'a mut Reader);

/// Reads a list's records.
pub struct ReadRecords<'a>(pub &'a mut Reader);

impl<'de> DeserializeSeed<'de> for ReadRecords<'_> {
    type Value = Vec<Record>;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Vec<Record>, D::Error> {
        d.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for ReadRecords<'_> {
    type Value = Vec<Record>;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a list of records")
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Vec<Record>, A::Error> {
        // What a batch that could not be read left.
        self.0.values.clear();
        self.0.way.clear();
        let mut out = vec![];
        loop {
            // Between two records, when no object is on its way through the names.
            if self.0.steps.len() > MAX_STEPS {
                *self.0 = Reader::default();
            }
            match a.next_element_seed(ReadRecord(self.0))? {
                Some(r) => out.push(r),
                None => return Ok(out),
            }
        }
    }
}

impl<'de> DeserializeSeed<'de> for ReadRecord<'_> {
    type Value = Record;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Record, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for ReadRecord<'_> {
    type Value = Record;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a value")
    }
    fn visit_unit<E>(self) -> Result<Record, E> {
        Ok(Record::Null)
    }
    fn visit_bool<E>(self, b: bool) -> Result<Record, E> {
        Ok(Record::Bool(b))
    }
    fn visit_u64<E>(self, n: u64) -> Result<Record, E> {
        Ok(Record::Number(n.into()))
    }
    fn visit_i64<E>(self, n: i64) -> Result<Record, E> {
        Ok(Record::Number(n.into()))
    }
    fn visit_f64<E>(self, n: f64) -> Result<Record, E> {
        Ok(Number::from_f64(n).map_or(Record::Null, Record::Number))
    }
    fn visit_str<E>(self, s: &str) -> Result<Record, E> {
        Ok(Record::Text(s.into()))
    }
    fn visit_string<E>(self, s: String) -> Result<Record, E> {
        Ok(s.into())
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Record, A::Error> {
        let first = self.0.values.len();
        while let Some(v) = a.next_element_seed(ReadRecord(self.0))? {
            self.0.values.push(v);
        }
        Ok(Record::List(self.0.values.drain(first..).collect()))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Record, A::Error> {
        let (first, named, mut step) = (self.0.values.len(), self.0.way.len(), 0);
        while let Some(next) = a.next_key_seed(ReadName(self.0, step))? {
            step = next;
            self.0.way.push(next);
            let v = a.next_value_seed(ReadRecord(self.0))?;
            self.0.values.push(v);
        }
        Ok(self.0.object(step, named, first))
    }
}

/// Reads a field's name, as the step it is after the names before it.
struct ReadName<'a>(&'a mut Reader, usize);

impl<'de> DeserializeSeed<'de> for ReadName<'_> {
    type Value = usize;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<usize, D::Error> {
        d.deserialize_str(self)
    }
}

impl Visitor<'_> for ReadName<'_> {
    type Value = usize;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a field's name")
    }
    fn visit_str<E>(self, name: &str) -> Result<usize, E> {
        Ok(self.0.step(self.1, name))
    }
}
