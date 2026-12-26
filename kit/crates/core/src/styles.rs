//! Shared styles and glyphs on the wire (`docs/protocol.md`, "Shared styles and glyphs"). An
//! interface sends each distinct resolved style once, as `["st", id, style]`, ahead of the first
//! element that uses it in the same batch; elements then carry `"tws": id` in place of
//! `"tw": style`. Icon glyphs (path data) are shared the same way: `["gl", id, glyph]`, and
//! `"gls": id` in place of `"glyph": glyph`.
//!
//! The ids are resolved while the batch is decoded, on the caller's thread. What reaches the tree is
//! the full `glyph` object, as if it had been written inline, and a pointer to the one [`ClassList`]
//! that every element with that style shares (T1100). No element ever holds an id, so an entry of the
//! table can be replaced or dropped without changing anything already drawn.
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
use std::sync::{Arc, Weak};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::props::{Glyph, Props};
use crate::record::{Reader, Record};
use crate::style::Style;
use crate::unread::{Unread, without_unread};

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

/// The number of the [`Drawing`] that a decoded record's field names.
pub fn drawing_named(field: &Record) -> Option<u64> {
    field.number_named("gls")
}

/// A class list as every element that has it shares it: what was sent, and what that reads to. It is
/// never changed: an element whose classes change points to another.
#[derive(Clone, Debug, PartialEq)]
pub struct ClassList {
    /// Without what could not be read.
    pub sent: Arc<Value>,
    pub read: Option<Arc<Style>>,
    /// What could not be read, for the log to name for each kind of element that has the list.
    pub unread: Vec<Unread>,
}

impl ClassList {
    fn read(sent: &Arc<Value>) -> ClassList {
        if let Ok(read) = Option::deserialize(&**sent) {
            return ClassList { sent: sent.clone(), read, unread: vec![] };
        }
        let mut alone = Map::from_iter([("tw".to_string(), Value::clone(sent))]);
        let (Props { tw, .. }, unread) = without_unread(&mut alone);
        ClassList { sent: Arc::new(alone.remove("tw").unwrap_or_default()), read: tw, unread }
    }
}

/// A style as it was defined, and its [`ClassList`] for as long as an element has it: an interface
/// never says that it is done with a style, and most of what it has defined is not on the screen.
#[derive(Debug)]
struct Defined {
    sent: Arc<Value>,
    list: Weak<ClassList>,
}

/// The styles and glyphs an interface has defined, by id (one id space for each).
#[derive(Default, Debug)]
pub struct StyleTable {
    styles: HashMap<u64, Defined>,
    glyphs: HashMap<u64, Value>,
    /// The glyphs that a record has named, by the same ids.
    drawings: HashMap<u64, Arc<Drawing>>,
    /// What reads the records, and has the names of their fields.
    pub records: Reader,
    /// What records named that is not defined, each said once.
    undefined: HashSet<String>,
}

impl StyleTable {
    /// Defines or replaces style `id`.
    pub fn define(&mut self, id: u64, style: Value) {
        self.styles.insert(id, Defined { sent: Arc::new(style), list: Weak::new() });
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

    /// How many styles are kept as read: those that an element has.
    pub fn read_count(&self) -> usize {
        self.styles.values().filter(|s| s.list.strong_count() > 0).count()
    }

    fn classes(&mut self, id: u64) -> Option<Arc<ClassList>> {
        let style = self.styles.get_mut(&id)?;
        Some(style.list.upgrade().unwrap_or_else(|| {
            let list = Arc::new(ClassList::read(&style.sent));
            style.list = Arc::downgrade(&list);
            list
        }))
    }

    /// How many glyphs are defined.
    pub fn glyph_count(&self) -> usize {
        self.glyphs.len()
    }

    /// Replaces a `gls` id in an element's props (or a patch) by the `glyph` it names, and takes out
    /// a `tws` id for the class list it names; a `null` id removes the value, and gives no list. An id
    /// that was never defined is an error.
    pub fn expand(&mut self, props: &mut Map<String, Value>) -> Result<Option<Option<Arc<ClassList>>>, String> {
        if let Some(id) = named(props, "gls", "glyph")? {
            let glyph = id.map(|id| self.glyphs.get(&id).cloned().ok_or_else(|| format!("gls: glyph {id} is not defined")));
            props.insert("glyph".into(), glyph.transpose()?.unwrap_or_default());
        }
        let Some(id) = named(props, "tws", "style")? else { return Ok(None) };
        props.remove("tw");
        let list = id.map(|id| self.classes(id).ok_or_else(|| format!("tws: style {id} is not defined")));
        list.transpose().map(Some)
    }

    /// Replaces the id in each field of `records` that names a glyph by the number of its
    /// [`Drawing`], and gives the drawings named, each once. A field whose id was never defined
    /// becomes null, and its row draws no icon: one icon must not cost the app its list, as
    /// refusing the batch would.
    pub fn expand_records(&mut self, records: &mut [Record]) -> Vec<Arc<Drawing>> {
        let mut named = HashMap::new();
        for field in records.iter_mut().flat_map(Record::values_mut) {
            let Some(id) = field.only("gls") else { continue };
            if let Some(d) = drawing_named(field).and_then(|id| self.drawing(id)) {
                field.values_mut()[0] = Record::Number(d.number.into());
                named.entry(d.number).or_insert(d);
                continue;
            }
            if self.undefined.insert(id.to_value().to_string()) {
                eprintln!("kit: a list's record names the icon {id}, which is not defined: its row shows none", id = id.to_value());
            }
            *field = Record::Null;
        }
        named.into_values().collect()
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

/// Takes the id under `key` out of `props`: `Some(None)` where it is `null`.
fn named(props: &mut Map<String, Value>, key: &str, what: &str) -> Result<Option<Option<u64>>, String> {
    match props.remove(key) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(v) => v.as_u64().map(|id| Some(Some(id))).ok_or_else(|| format!("{key}: expected a {what} id, got {v}")),
    }
}
