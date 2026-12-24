//! A template list's record as the core keeps it (`docs/lists.md`, "What a record weighs"): there are
//! as many as rows, and nearly all of a list has the same fields. As JSON objects each held its fields'
//! names and a map of its own, 3.4 KB for a file whose record is 235 bytes of text (T1145).
//!
//! Here an object is its values in a row and a pointer to its [`Shape`], the names, which every
//! object with the same names shares. A record is never changed: another takes its place.

use std::collections::HashMap;
use std::sync::Arc;

use serde::ser::{Serialize, SerializeMap, Serializer};
use serde_json::{Map, Number, Value};

/// The names of an object's fields, in the order of its values: sorted, as a JSON object here is.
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

/// The shapes an interface's records have had, so that a record that comes alone shares the names of
/// those before it.
#[derive(Debug, Default)]
pub struct Shapes {
    known: HashMap<u64, Vec<Shape>>,
    /// How many are known, and how many may be before those no record has are let go.
    count: usize,
    limit: usize,
}

/// Fewer than this are never looked through.
const FEW_SHAPES: usize = 64;

impl Shapes {
    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    fn of(&mut self, object: &Map<String, Value>) -> Shape {
        let hash = hash(object.keys().map(String::as_str));
        let same = |s: &&Shape| s.len() == object.len() && s.iter().zip(object.keys()).all(|(a, b)| **a == **b);
        if let Some(shape) = self.known.get(&hash).and_then(|all| all.iter().find(same)) {
            return shape.clone();
        }
        if self.count >= self.limit.max(FEW_SHAPES) {
            self.known.retain(|_, all| {
                all.retain(|s| Arc::strong_count(s) > 1);
                !all.is_empty()
            });
            self.count = self.known.values().map(Vec::len).sum();
            self.limit = 2 * self.count;
        }
        let shape: Shape = object.keys().map(|k| k.as_str().into()).collect();
        self.known.entry(hash).or_default().push(shape.clone());
        self.count += 1;
        shape
    }
}

fn hash<'a>(names: impl Iterator<Item = &'a str>) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    names.for_each(|n| n.hash(&mut h));
    h.finish()
}

impl Record {
    pub fn read(value: Value, shapes: &mut Shapes) -> Record {
        match value {
            Value::Null => Record::Null,
            Value::Bool(b) => Record::Bool(b),
            Value::Number(n) => Record::Number(n),
            Value::String(s) => Record::Text(s.into()),
            Value::Array(a) => Record::List(a.into_iter().map(|v| Record::read(v, shapes)).collect()),
            Value::Object(o) => {
                let shape = shapes.of(&o);
                Record::Object(Box::new(Object { shape, values: o.into_iter().map(|(_, v)| Record::read(v, shapes)).collect() }))
            }
        }
    }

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

    /// The number N of an object that is `{"<name>": N}` and nothing more: how a record names a
    /// picture or a drawing.
    pub fn number_named(&self, name: &str) -> Option<u64> {
        match (self.values(), self.get(name)?) {
            ([_], Record::Number(n)) => n.as_u64(),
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

/// One by itself, whose shapes are shared with no other: for a test, or a tool.
impl From<Value> for Record {
    fn from(value: Value) -> Record {
        Record::read(value, &mut Shapes::default())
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
