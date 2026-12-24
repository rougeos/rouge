//! Shared styles and glyphs on the wire (`docs/protocol.md`, "Shared styles and glyphs"). An
//! interface sends each distinct resolved style once, as `["st", id, style]`, ahead of the first
//! element that uses it in the same batch; elements then carry `"tws": id` in place of
//! `"tw": style`. Icon glyphs (path data) are shared the same way: `["gl", id, glyph]`, and
//! `"gls": id` in place of `"glyph": glyph`.
//!
//! The ids are resolved while the batch is decoded, on the caller's thread: what reaches the tree
//! is the full `tw` or `glyph` object, as if it had been written inline. No element ever holds an
//! id, so an entry of the table can be replaced or dropped without changing anything already
//! drawn.
//!
//! An id names one content for its interface: a style whose content changes (a theme saved, a
//! hot update) is new content and gets a new id. A definition always replaces what the id held,
//! so an interface that starts again from id 1 (a restarted script) cannot be given an older
//! content. The table lives as long as the interface that fills it (for React, its thread).
//!
//! A record of a template list names its icon the same way, `{"gls": id}` in a field. There are as
//! many records as rows, so the drawing is not put back in each: they share one [`Drawing`], which
//! the list holds while a record names it (`crate::template`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::props::Glyph;
use crate::record::{Record, Shapes};

/// A glyph as records name it: one, however many rows show it. Its number is the process's own and
/// is never given twice, unlike the interface's id for it: an interface that starts again counts
/// from 1, and a list that is still there must not show the new one's drawings.
#[derive(Debug)]
pub struct Drawing {
    pub number: u64,
    pub glyph: Arc<Glyph>,
}

impl PartialEq for Drawing {
    fn eq(&self, other: &Self) -> bool {
        self.number == other.number
    }
}

/// The glyph a record's field names, `{"gls": N}`.
fn glyph_named(field: &Value) -> Option<&Value> {
    field.as_object().filter(|o| o.len() == 1)?.get("gls")
}

/// The number of the [`Drawing`] that a value read from a record names.
pub fn drawing_named(value: &Value) -> Option<u64> {
    glyph_named(value)?.as_u64()
}

/// The styles and glyphs an interface has defined, by id (one id space for each).
#[derive(Default, Debug)]
pub struct StyleTable {
    styles: HashMap<u64, Value>,
    glyphs: HashMap<u64, Value>,
    /// The glyphs that a record has named, by the same ids.
    drawings: HashMap<u64, Arc<Drawing>>,
    /// The names of the records' fields, each set of them once.
    shapes: Shapes,
    /// What records named that is not defined, each said once.
    undefined: HashSet<String>,
}

impl StyleTable {
    /// Defines or replaces style `id`.
    pub fn define(&mut self, id: u64, style: Value) {
        self.styles.insert(id, style);
    }

    /// Defines or replaces glyph `id`.
    pub fn define_glyph(&mut self, id: u64, glyph: Value) {
        self.drawings.remove(&id);
        self.glyphs.insert(id, glyph);
    }

    /// How many styles are defined.
    pub fn len(&self) -> usize {
        self.styles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.styles.is_empty()
    }

    /// How many glyphs are defined.
    pub fn glyph_count(&self) -> usize {
        self.glyphs.len()
    }

    /// Replaces a `tws` id in an element's props (or a patch) by the `tw` style it names, and a
    /// `gls` id by the `glyph` it names; a `null` id removes the value. An id that was never
    /// defined is an error.
    pub fn expand(&self, props: &mut Map<String, Value>) -> Result<(), String> {
        resolve(&self.styles, props, "tws", "tw", "style")?;
        resolve(&self.glyphs, props, "gls", "glyph", "glyph")
    }

    /// Replaces the id in each field of `records` that names a glyph by the number of its
    /// [`Drawing`], and gives the drawings named, each once. A field whose id was never defined
    /// becomes null, and its row draws no icon: one icon must not cost the app its list, as
    /// refusing the batch would.
    pub fn expand_records(&mut self, records: &mut [Value]) -> Vec<Arc<Drawing>> {
        let mut named = HashMap::new();
        for field in records.iter_mut().filter_map(Value::as_object_mut).flat_map(|r| r.values_mut()) {
            let Some(id) = glyph_named(field) else { continue };
            if let Some(d) = id.as_u64().and_then(|id| self.drawing(id)) {
                field["gls"] = d.number.into();
                named.entry(d.number).or_insert(d);
                continue;
            }
            if self.undefined.insert(id.to_string()) {
                eprintln!("kit: a list's record names the icon {id}, which is not defined: its row shows none");
            }
            *field = Value::Null;
        }
        named.into_values().collect()
    }

    /// Records as a list keeps them.
    pub fn keep_records(&mut self, records: Vec<Value>) -> Vec<Record> {
        records.into_iter().map(|r| Record::read(r, &mut self.shapes)).collect()
    }

    fn drawing(&mut self, id: u64) -> Option<Arc<Drawing>> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        if let Some(d) = self.drawings.get(&id) {
            return Some(d.clone());
        }
        let glyph = Arc::new(Glyph::deserialize(self.glyphs.get(&id)?).ok()?);
        let d = Arc::new(Drawing { number: NEXT.fetch_add(1, Ordering::Relaxed), glyph });
        self.drawings.insert(id, d.clone());
        Some(d)
    }
}

fn resolve(table: &HashMap<u64, Value>, props: &mut Map<String, Value>, from: &str, to: &str, what: &str) -> Result<(), String> {
    let Some(v) = props.remove(from) else { return Ok(()) };
    let value = match v {
        Value::Null => Value::Null,
        v => {
            let id = v.as_u64().ok_or_else(|| format!("{from}: expected a {what} id, got {v}"))?;
            table.get(&id).cloned().ok_or_else(|| format!("{from}: {what} {id} is not defined"))?
        }
    };
    props.insert(to.into(), value);
    Ok(())
}
