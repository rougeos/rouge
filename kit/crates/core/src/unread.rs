//! A value the module cannot read costs only itself (T975): the word of a newer app, a wrong type.
//! Everything beside it is kept, inside a style too, and the log names it.
//!
//! Nothing here runs while every value can be read: the callers decode the whole first.

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

/// A value that was left out: where it stood (`tw.cursor`), and what the decoder said of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Unread {
    pub at: String,
    pub why: String,
}

/// Takes out of `raw` what a `T` cannot read, and decodes the rest.
pub fn without_unread<T: DeserializeOwned + Default>(raw: &mut Map<String, Value>) -> (T, Vec<Unread>) {
    let mut unread = Vec::new();
    keep_read(raw, "", &|v: &Value| T::deserialize(v).map(drop).map_err(|e| e.to_string()), &mut unread);
    let read = T::deserialize(&*raw).unwrap_or_else(|e| {
        // Each value can be read, and not all of them together.
        unread.push(Unread { at: "all of them".into(), why: e.to_string() });
        T::default()
    });
    (read, unread)
}

/// Keeps the entries of `map` that `read` takes on their own. One it refuses is looked into when it
/// is an object that may be empty (a style, not a transition that needs its duration): what cannot
/// be read is taken out of it, and the object stays.
fn keep_read(map: &mut Map<String, Value>, at: &str, read: &dyn Fn(&Value) -> Result<(), String>, unread: &mut Vec<Unread>) {
    let alone = |key: &str, value: Value| read(&Value::Object(Map::from_iter([(key.to_string(), value)])));
    map.retain(|key, value| {
        let Err(why) = alone(key, value.clone()) else { return true };
        let at = format!("{at}{key}");
        if let Value::Object(inner) = value
            && alone(key, Value::Object(Map::new())).is_ok()
        {
            keep_read(inner, &format!("{at}."), &|v| alone(key, v.clone()), unread);
            return true;
        }
        unread.push(Unread { at, why });
        false
    });
}
