//! Shared styles on the wire (`docs/protocol.md`, "Shared styles"). An interface sends each
//! distinct resolved style once, as `["st", id, style]`, ahead of the first element that uses it
//! in the same batch; elements then carry `"tws": id` in place of `"tw": style`.
//!
//! The ids are resolved while the batch is decoded, on the caller's thread: what reaches the tree
//! is the full `tw` object, as if it had been written inline. No element ever holds an id, so an
//! entry of the table can be replaced or dropped without changing anything already drawn.
//!
//! An id names one content for its interface: a style whose content changes (a theme saved, a
//! hot update) is new content and gets a new id. A definition always replaces what the id held,
//! so an interface that starts again from id 1 (a restarted script) cannot be given an older
//! content. The table lives as long as the interface that fills it (for React, its thread).

use std::collections::HashMap;

use serde_json::{Map, Value};

/// The styles an interface has defined, by id.
#[derive(Default, Debug)]
pub struct StyleTable {
    styles: HashMap<u64, Value>,
}

impl StyleTable {
    /// Defines or replaces style `id`.
    pub fn define(&mut self, id: u64, style: Value) {
        self.styles.insert(id, style);
    }

    /// How many styles are defined.
    pub fn len(&self) -> usize {
        self.styles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.styles.is_empty()
    }

    /// Replaces a `tws` id in an element's props (or a patch) by the `tw` style it names; a `null`
    /// id removes the style. An id that was never defined is an error.
    pub fn expand(&self, props: &mut Map<String, Value>) -> Result<(), String> {
        let Some(v) = props.remove("tws") else { return Ok(()) };
        let tw = match v {
            Value::Null => Value::Null,
            v => {
                let id = v.as_u64().ok_or_else(|| format!("tws: expected a style id, got {v}"))?;
                self.styles.get(&id).cloned().ok_or_else(|| format!("tws: style {id} is not defined"))?
            }
        };
        props.insert("tw".into(), tw);
        Ok(())
    }
}
