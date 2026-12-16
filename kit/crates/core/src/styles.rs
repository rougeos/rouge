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

use std::collections::HashMap;

use serde_json::{Map, Value};

/// The styles and glyphs an interface has defined, by id (one id space for each).
#[derive(Default, Debug)]
pub struct StyleTable {
    styles: HashMap<u64, Value>,
    glyphs: HashMap<u64, Value>,
}

impl StyleTable {
    /// Defines or replaces style `id`.
    pub fn define(&mut self, id: u64, style: Value) {
        self.styles.insert(id, style);
    }

    /// Defines or replaces glyph `id`.
    pub fn define_glyph(&mut self, id: u64, glyph: Value) {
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
