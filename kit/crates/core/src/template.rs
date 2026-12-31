//! Row templates: rows the core builds itself (`docs/lists.md`).
//!
//! A template list (`tlist`) holds records (JSON objects) and one row template: an element
//! subtree whose props may be bound to fields of the record. The core instantiates a row for any
//! index while drawing, with no round trip to the interface. Everything here is by meaning:
//! field paths, formats, conditions, choices between styles; nothing names a renderer.
//!
//! Wire form of a template node:
//!
//! ```json
//! {"kind": "view", "props": {"tw": {...}, "role": "listitem"},
//!  "bind": {"id": E, "label": E, "description": E, "text": E, "checked": E, "selected": E, "expanded": E, "shown": E, "glyph": E, "filled": E, "pixels": E, "disabled": E, "offer": E,
//!           "actionsDisabled": [E, null]},
//!  "styles": [{"by": E, "cases": {"true": {...}, "false": {...}}}],
//!  "on": {"press": 3, "longPress": 4, "context": 6, "actions": [5]},
//!  "children": [ ... ]}
//! ```
//!
//! where `E` is an expression: `{"f": "path.to.field"}`, `{"lit": v}`, `{"cat": [E, ...]}`
//! (text joined), `{"fmt": "bytes"|"date"|"time"|"datetime"|"number"|"relative", "of": E}`,
//! `{"plural": E, "one": "# file", "other": "# files"}`, `{"not": E}`,
//! `{"eq": [E, E]}`, `{"case": E, "cases": {"value": E}, "else": E}`. A string is text as is.
//!
//! `actionsDisabled` holds one entry for each of the node's named actions, in their order: true for a
//! record that does not have the action, `null` for an action that every record has.
//!
//! A template node is a `view`, a `text`, an `icon` or an `image`. An icon's glyph (`{"v", "o", "f"}`, as the
//! element's prop) may be bound, to a field that holds one or names it by number
//! ([`crate::styles::Drawing`]), or to a `case` choosing one glyph per value of a field;
//! so may whether it is drawn filled. An image draws decoded pixels only, their number usually bound
//! (`pixels`); fitted whole (`contain`) in a box of both sides in points, it takes the picture's
//! own shape inside that box.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::image::{Fit, Named, Pixels, Source, fields_named};
use crate::props::{Offer, Props};
use crate::protocol::Kind;
use crate::record::Record;
use crate::style::{Length, Style};
use crate::styles::{Drawing, drawing_named};
use crate::unread::{Unread, without_unread};

/// A value computed from a record.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Lit(Record),
    Field(Vec<String>),
    Cat(Vec<Expr>),
    Fmt(Format, Box<Expr>),
    Plural { n: Box<Expr>, one: String, other: String },
    Not(Box<Expr>),
    Eq(Box<Expr>, Box<Expr>),
    Case { of: Box<Expr>, cases: HashMap<String, Expr>, other: Option<Box<Expr>> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// A byte count: `980 bytes`, `1.2 KB`, `34 MB` (powers of 1000, as the macOS Finder).
    Bytes,
    /// Milliseconds since the epoch, as a date `2026-12-15` (UTC until locales exist).
    Date,
    /// As a time `14:05` (UTC).
    Time,
    DateTime,
    /// A number with thousands separators: `12,345`.
    Number,
    /// Milliseconds since the epoch relative to now: `now`, `5 min`, `3 h`, `2 d`, or the date.
    Relative,
}

impl Expr {
    pub fn decode(v: &Value) -> Result<Expr, String> {
        Ok(match v {
            Value::Object(m) => {
                let sub = |k: &str| m.get(k).map(Expr::decode).transpose();
                if let Some(f) = m.get("f").and_then(Value::as_str) {
                    Expr::Field(f.split('.').map(str::to_string).collect())
                } else if let Some(l) = m.get("lit") {
                    Expr::Lit(l.clone().into())
                } else if let Some(Value::Array(a)) = m.get("cat") {
                    Expr::Cat(a.iter().map(Expr::decode).collect::<Result<_, _>>()?)
                } else if let Some(f) = m.get("fmt").and_then(Value::as_str) {
                    let fmt = match f {
                        "bytes" => Format::Bytes,
                        "date" => Format::Date,
                        "time" => Format::Time,
                        "datetime" => Format::DateTime,
                        "number" => Format::Number,
                        "relative" => Format::Relative,
                        o => return Err(format!("unknown format {o:?}")),
                    };
                    Expr::Fmt(fmt, Box::new(sub("of")?.ok_or("fmt needs `of`")?))
                } else if let Some(n) = m.get("plural") {
                    let s = |k: &str| m.get(k).and_then(Value::as_str).unwrap_or("#").to_string();
                    Expr::Plural { n: Box::new(Expr::decode(n)?), one: s("one"), other: s("other") }
                } else if let Some(n) = m.get("not") {
                    Expr::Not(Box::new(Expr::decode(n)?))
                } else if let Some(Value::Array(a)) = m.get("eq") {
                    if a.len() != 2 {
                        return Err("eq takes two expressions".into());
                    }
                    Expr::Eq(Box::new(Expr::decode(&a[0])?), Box::new(Expr::decode(&a[1])?))
                } else if let Some(of) = m.get("case") {
                    let mut cases = HashMap::new();
                    for (k, v) in m.get("cases").and_then(Value::as_object).ok_or("case needs `cases`")? {
                        cases.insert(k.clone(), Expr::decode(v)?);
                    }
                    Expr::Case { of: Box::new(Expr::decode(of)?), cases, other: sub("else")?.map(Box::new) }
                } else {
                    return Err(format!("not an expression: {v}"));
                }
            }
            v => Expr::Lit(v.clone().into()),
        })
    }

    /// Its value for a record: the record's own field or the template's own value where it is one, so
    /// that a row copies nothing it only looks at.
    pub fn eval<'a>(&'a self, rec: &'a Record, now_ms: f64) -> Cow<'a, Record> {
        let text = |s: String| Cow::Owned(s.into());
        match self {
            Expr::Lit(v) => Cow::Borrowed(v),
            Expr::Field(path) => {
                let field = path.iter().try_fold(rec, |v, name| v.get(name));
                field.map_or(Cow::Owned(Record::Null), Cow::Borrowed)
            }
            Expr::Cat(parts) => {
                let mut out = String::new();
                parts.iter().for_each(|p| out.push_str(&text_of(&p.eval(rec, now_ms))));
                text(out)
            }
            Expr::Fmt(f, of) => text(format(*f, &of.eval(rec, now_ms), now_ms)),
            Expr::Plural { n, one, other } => {
                let n = n.eval(rec, now_ms).as_f64().unwrap_or(0.0);
                let form = if n == 1.0 { one } else { other };
                text(form.replace('#', &format_number(Format::Number, n, now_ms)))
            }
            Expr::Not(e) => Cow::Owned(Record::Bool(!truthy(&e.eval(rec, now_ms)))),
            Expr::Eq(a, b) => Cow::Owned(Record::Bool(a.eval(rec, now_ms) == b.eval(rec, now_ms))),
            Expr::Case { of, cases, other } => match cases.get(&*text_of(&of.eval(rec, now_ms))).or(other.as_deref()) {
                Some(e) => e.eval(rec, now_ms),
                None => Cow::Owned(Record::Null),
            },
        }
    }
}

/// JavaScript's truthiness, which is what a developer writing `{r.unread && …}` means.
pub fn truthy(v: &Record) -> bool {
    match v {
        Record::Null => false,
        Record::Bool(b) => *b,
        Record::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Record::Text(s) => !s.is_empty(),
        _ => true,
    }
}

/// A value as text: strings as they are, whole numbers without a decimal point, null as nothing.
pub fn text_of(v: &Record) -> Cow<'_, str> {
    Cow::Owned(match v {
        Record::Null => return Cow::Borrowed(""),
        Record::Text(s) => return Cow::Borrowed(s),
        Record::Bool(b) => return Cow::Borrowed(if *b { "true" } else { "false" }),
        Record::Number(n) => match n.as_f64() {
            Some(f) if f.fract() == 0.0 && f.abs() < 1e15 => (f as i64).to_string(),
            _ => n.to_string(),
        },
        o => o.to_value().to_string(),
    })
}

fn group(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// Days since 1970-01-01 to (year, month, day), proleptic Gregorian (Howard Hinnant's method).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + (m <= 2) as i64, m, d)
}

pub fn format(f: Format, v: &Record, now_ms: f64) -> String {
    match v.as_f64() {
        Some(x) => format_number(f, x, now_ms),
        None => text_of(v).into_owned(),
    }
}

fn format_number(f: Format, x: f64, now_ms: f64) -> String {
    let date = |ms: f64| {
        let (y, m, d) = civil((ms / 86_400_000.0).floor() as i64);
        format!("{y:04}-{m:02}-{d:02}")
    };
    let time = |ms: f64| {
        let s = (ms / 1000.0).floor() as i64;
        format!("{:02}:{:02}", s.rem_euclid(86_400) / 3600, s.rem_euclid(3600) / 60)
    };
    match f {
        Format::Number => {
            if x.fract() == 0.0 { group(x as i64) } else { format!("{}.{}", group(x.trunc() as i64), format!("{:.2}", x.fract().abs()).trim_start_matches("0.")) }
        }
        Format::Bytes => {
            if x < 1000.0 {
                format!("{} bytes", x as i64)
            } else {
                let units = ["KB", "MB", "GB", "TB", "PB"];
                let mut v = x / 1000.0;
                let mut u = 0;
                while v >= 1000.0 && u < units.len() - 1 {
                    v /= 1000.0;
                    u += 1;
                }
                if v < 10.0 { format!("{v:.1} {}", units[u]) } else { format!("{} {}", v.round() as i64, units[u]) }
            }
        }
        Format::Date => date(x),
        Format::Time => time(x),
        Format::DateTime => format!("{} {}", date(x), time(x)),
        Format::Relative => {
            let s = ((now_ms - x) / 1000.0).max(0.0);
            if s < 60.0 {
                "now".into()
            } else if s < 3600.0 {
                format!("{} min", (s / 60.0) as i64)
            } else if s < 86_400.0 {
                format!("{} h", (s / 3600.0) as i64)
            } else if s < 7.0 * 86_400.0 {
                format!("{} d", (s / 86_400.0) as i64)
            } else {
                date(x)
            }
        }
    }
}

/// A style chosen by the value of an expression.
#[derive(Clone, Debug, PartialEq)]
pub struct StyleCase {
    pub by: Expr,
    pub cases: HashMap<String, Style>,
}

/// One node of a template, decoded once.
#[derive(Clone, Debug, PartialEq)]
pub struct TNode {
    pub kind: Kind,
    /// The props that do not depend on the record.
    pub props: Props,
    pub bind_id: Option<Expr>,
    pub bind_label: Option<Expr>,
    pub bind_text: Option<Expr>,
    /// What a screen reader is told after the name; none for a record without the value.
    pub bind_description: Option<Expr>,
    pub bind_checked: Option<Expr>,
    /// The selected state (a list's selected row: `selected` styles, reported as selected).
    pub bind_selected: Option<Expr>,
    /// The expanded state (a disclosure row's: `open` styles when true, reported as expanded or
    /// collapsed); null or missing for a row that does not expand.
    pub bind_expanded: Option<Expr>,
    /// Shown only while this is truthy.
    pub bind_shown: Option<Expr>,
    /// An icon's glyph (a glyph object, or null for none).
    pub bind_glyph: Option<Expr>,
    /// Whether an icon is drawn filled.
    pub bind_filled: Option<Expr>,
    /// An image's decoded pixels: a field that names them, `{"pixels": N}`; null for none.
    pub bind_pixels: Option<Expr>,
    /// Whether the node is disabled: it takes no press, and assistive technology hears so.
    pub bind_disabled: Option<Expr>,
    /// What a drag that begins on the node carries ([`crate::props::Offer`]; null for nothing).
    pub bind_offer: Option<Expr>,
    /// Whether a record is without each of the named actions, in the order of `props.actions`.
    pub bind_actions_disabled: Vec<Option<Expr>>,
    pub styles: Vec<StyleCase>,
    /// Action number to report when the node is pressed.
    pub on_press: Option<u32>,
    /// Action number to report when a press is held still on the node.
    pub on_long_press: Option<u32>,
    /// Action number to report on a secondary press on the node.
    pub on_context: Option<u32>,
    /// Action numbers to report for the node's named actions, in the order of their names in
    /// `props.actions`.
    pub on_actions: Vec<u32>,
    pub children: Vec<TNode>,
}

impl TNode {
    /// Whether a row holds something that takes the keyboard's focus, the row included.
    pub fn takes_focus(&self) -> bool {
        !self.props.disabled
            && (self.props.focusable.unwrap_or(self.on_press.is_some() || self.kind == Kind::Input) || self.children.iter().any(TNode::takes_focus))
    }
}

#[derive(Deserialize)]
struct Wire {
    kind: String,
    #[serde(default)]
    props: Map<String, Value>,
    #[serde(default)]
    bind: Map<String, Value>,
    #[serde(default)]
    styles: Vec<WireCase>,
    #[serde(default)]
    on: Map<String, Value>,
    #[serde(default)]
    children: Vec<Value>,
}

#[derive(Deserialize)]
struct WireCase {
    by: Value,
    cases: Map<String, Value>,
}

impl TNode {
    /// Decodes a template, all of it or nothing.
    pub fn decode(v: &Value) -> Result<TNode, String> {
        let mut unread = Vec::new();
        let node = TNode::read(v, &mut unread)?;
        match unread.first() {
            Some(u) => Err(format!("{}: {}", u.at, u.why)),
            None => Ok(node),
        }
    }

    /// Decodes a template without the props, bindings and style cases that cannot be read, which go
    /// to `unread`. A part whose `shown` cannot be read is not shown: drawn in every row, it would
    /// say of each what is true of a few.
    pub fn read(v: &Value, unread: &mut Vec<Unread>) -> Result<TNode, String> {
        let mut w: Wire = serde_json::from_value(v.clone()).map_err(|e| format!("bad template node: {e}"))?;
        let kind = match Kind::parse(&w.kind) {
            Some(k @ (Kind::View | Kind::Text | Kind::Icon | Kind::Image)) => k,
            _ => return Err(format!("a template row may hold views, texts, icons and images, not {:?}", w.kind)),
        };
        let within = |mut u: Unread, part: &str| {
            u.at = format!("template.{}.{part}{}", kind.name(), u.at);
            u
        };
        let props = Props::decode(&w.props).unwrap_or_else(|_| {
            let (props, left) = without_unread(&mut w.props);
            unread.extend(left.into_iter().map(|u| within(u, "")));
            props
        });
        // A file or bytes would be read and decoded after the row is drawn: a row is whole in its
        // first frame.
        if props.image.as_ref().is_some_and(|i| !matches!(i.source, Source::Pixels(_))) {
            return Err("an image in a template row draws decoded pixels, not a file or bytes".into());
        }
        let mut b = |k: &str| {
            w.bind.get(k).and_then(|v| {
                Expr::decode(v).map_err(|why| unread.push(within(Unread { at: k.into(), why }, "bind."))).ok()
            })
        };
        let (bind_id, bind_label, bind_text) = (b("id"), b("label"), b("text"));
        let (bind_checked, bind_selected, bind_expanded) = (b("checked"), b("selected"), b("expanded"));
        let (bind_glyph, bind_filled, bind_pixels) = (b("glyph"), b("filled"), b("pixels"));
        let bind_disabled = b("disabled");
        let bind_description = b("description");
        let bind_offer = b("offer");
        let bind_shown = b("shown").or_else(|| w.bind.contains_key("shown").then_some(Expr::Lit(Record::Bool(false))));
        let bind_actions_disabled = w.bind.get("actionsDisabled").and_then(Value::as_array).into_iter().flatten().enumerate()
            .map(|(i, e)| {
                if e.is_null() { return None; }
                Expr::decode(e).map_err(|why| unread.push(within(Unread { at: format!("actionsDisabled.{i}"), why }, "bind."))).ok()
            })
            .collect();
        let mut styles = Vec::new();
        for c in w.styles {
            let by = match Expr::decode(&c.by) {
                Ok(by) => by,
                Err(why) => {
                    unread.push(within(Unread { at: "by".into(), why }, "styles."));
                    continue;
                }
            };
            let mut cases = HashMap::new();
            for (k, s) in c.cases {
                let style = serde_json::from_value::<Style>(s.clone()).unwrap_or_else(|e| {
                    let (style, left) = match s {
                        Value::Object(mut s) => without_unread(&mut s),
                        _ => (Style::default(), vec![Unread { at: "case".into(), why: e.to_string() }]),
                    };
                    unread.extend(left.into_iter().map(|u| within(u, "styles.")));
                    style
                });
                cases.insert(k, style);
            }
            styles.push(StyleCase { by, cases });
        }
        let action = |name: &str| w.on.get(name).and_then(Value::as_u64).map(|n| n as u32);
        Ok(TNode {
            kind,
            props,
            bind_id,
            bind_label,
            bind_text,
            bind_description,
            bind_checked,
            bind_selected,
            bind_expanded,
            bind_shown,
            bind_glyph,
            bind_filled,
            bind_pixels,
            bind_disabled,
            bind_offer,
            bind_actions_disabled,
            styles,
            on_press: action("press"),
            on_long_press: action("longPress"),
            on_context: action("context"),
            on_actions: w.on.get("actions").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_u64).map(|n| n as u32).collect(),
            children: w.children.iter().map(|c| TNode::read(c, unread)).collect::<Result<_, _>>()?,
        })
    }

    /// Counts this node and its descendants.
    pub fn size(&self) -> usize {
        1 + self.children.iter().map(TNode::size).sum::<usize>()
    }

    /// The props of this node for a record: the static ones with the bound ones set. `None`
    /// when the node is not shown for this record.
    pub fn props_for(&self, rec: &Record, now_ms: f64) -> Option<Props> {
        if let Some(e) = &self.bind_shown
            && !truthy(&e.eval(rec, now_ms))
        {
            return None;
        }
        let mut p = self.props.clone();
        if let Some(e) = &self.bind_id {
            p.id = Some(text_of(&e.eval(rec, now_ms)).into_owned());
        }
        if let Some(e) = &self.bind_label {
            p.label = Some(text_of(&e.eval(rec, now_ms)).into_owned());
        }
        if let Some(e) = &self.bind_description {
            let v = e.eval(rec, now_ms);
            // A record without the value leaves the node with what it had, and costs it nothing:
            // no rare props are made for it.
            if !matches!(*v, Record::Null) {
                p.rare_mut().description = Some(text_of(&v).into_owned());
            }
        }
        if let Some(e) = &self.bind_text {
            p.text = Some(text_of(&e.eval(rec, now_ms)).into_owned());
        }
        if let Some(e) = &self.bind_checked {
            p.checked = Some(truthy(&e.eval(rec, now_ms)));
        }
        if let Some(e) = &self.bind_selected {
            p.selected = truthy(&e.eval(rec, now_ms));
        }
        if let Some(e) = &self.bind_disabled {
            p.disabled = truthy(&e.eval(rec, now_ms));
        }
        if let Some(e) = &self.bind_offer {
            let offer: Option<Offer> = serde_json::from_value(e.eval(rec, now_ms).to_value()).ok();
            // Most rows offer nothing, and need no rare props for that.
            if offer.is_some() {
                p.rare_mut().offer = offer;
            }
        }
        for (n, e) in self.bind_actions_disabled.iter().enumerate().take(p.actions.len()) {
            if e.as_ref().is_some_and(|e| truthy(&e.eval(rec, now_ms))) {
                p.rare_mut().actions[n] = None;
            }
        }
        if let Some(e) = &self.bind_expanded {
            // A field that is null or missing: the row does not expand (a leaf).
            let v = e.eval(rec, now_ms);
            p.expanded = if matches!(*v, Record::Null) { None } else { Some(truthy(&v)) };
        }
        if let Some(e) = &self.bind_glyph {
            let v = e.eval(rec, now_ms);
            // A drawing the record names is the list's to give ([`ListData::props_for`]).
            p.glyph = if drawing_named(&v).is_some() { None } else { serde_json::from_value(v.to_value()).ok() };
        }
        if let Some(e) = &self.bind_filled {
            p.filled = truthy(&e.eval(rec, now_ms));
        }
        for c in &self.styles {
            if let Some(s) = c.cases.get(&*text_of(&c.by.eval(rec, now_ms))) {
                Arc::make_mut(p.tw.get_or_insert_default()).merge(s);
            }
        }
        if let Some(e) = &self.bind_pixels {
            let named = e.eval(rec, now_ms).number_named("pixels");
            let fitted = match (named, &mut p.rare_mut().image) {
                (Some(id), Some(i)) => {
                    // Held by the list, whose record names them: a row built once and kept for
                    // later would hold a picture the record has since replaced.
                    i.source = Source::Pixels(Named { id, pixels: None });
                    (i.fit == Fit::Contain).then_some(id)
                }
                (_, image) => {
                    *image = None;
                    None
                }
            };
            if let Some(id) = fitted {
                fit_box(&mut p.tw, id);
            }
        }
        if self.on_press.is_some() {
            p.ev |= crate::protocol::listen::PRESS;
        }
        if self.on_long_press.is_some() {
            p.ev |= crate::protocol::listen::LONG_PRESS;
        }
        if self.on_context.is_some() {
            p.ev |= crate::protocol::listen::CONTEXT;
        }
        Some(p)
    }
}

/// Gives a style with both sides in points the shape of the picture `id` fitted inside them, so that
/// corners and a border are the picture's own. A row's style is one for every record, so its box
/// cannot be written to each picture's shape; decoded pixels' size is known before the row is laid
/// out, so nothing moves.
fn fit_box(style: &mut Option<Arc<Style>>, id: u64) {
    if let Some(s) = style
        && let (Some(Length::Points(w)), Some(Length::Points(h))) = (s.w, s.h)
        && let Some(pixels) = crate::image::pixels(id)
    {
        let [w, h] = crate::image::fitted(pixels.size, [w, h]);
        let s = Arc::make_mut(s);
        s.w = Some(Length::Points(w));
        s.h = Some(Length::Points(h));
    }
}

/// [`ListData::reorder_fields`].
#[derive(Clone, Debug, Deserialize)]
pub struct ReorderFields {
    pub block: String,
    pub group: String,
    pub movable: String,
}

/// A template list's state in the core: its template and its records.
#[derive(Clone, Debug, Default)]
pub struct ListData {
    pub template: Option<TNode>,
    /// The record field that identifies a record (its key), for events and for keeping a row's
    /// identity while records move.
    pub key_field: Option<String>,
    /// The record field that says whether a row is one of those a reader counts. Without it, every
    /// row is.
    pub counted_field: Option<String>,
    /// The record fields that say how rows are put in another order by dragging ([`crate::reorder`]):
    /// the block a row moves with, its group, and whether it moves. None for a list that is not.
    pub reorder_fields: Option<ReorderFields>,
    pub records: Vec<Record>,
    /// Moves on every change to the records or the template.
    pub version: u64,
    /// Per record, the version at which it last changed (for reusing what was built).
    pub changed: Vec<u64>,
    /// The decoded pixels the records name.
    pixels: Held<Pixels>,
    /// The drawings the records name for their icons.
    drawings: Held<Drawing>,
}

/// What a list's records name, by number, each with how many fields name it: held while one does.
type Held<T> = HashMap<u64, (Arc<T>, usize)>;

/// One more field names `number`; `find` gives what it is when no other does.
fn hold<T>(held: &mut Held<T>, number: u64, find: impl FnOnce() -> Option<Arc<T>>) {
    if let Some((_, uses)) = held.get_mut(&number) {
        *uses += 1;
    } else if let Some(found) = find() {
        held.insert(number, (found, 1));
    }
}

/// One field fewer names `number`.
fn let_go<T>(held: &mut Held<T>, number: u64) {
    if let Some((_, uses)) = held.get_mut(&number) {
        *uses -= 1;
        if *uses == 0 {
            held.remove(&number);
        }
    }
}

/// The numbers of the drawings that a record names in its fields.
fn drawings_named(record: &Record) -> impl Iterator<Item = u64> + '_ {
    record.values().iter().filter_map(drawing_named)
}

impl ListData {
    /// The key of record `i`, as text: its key field, or its index.
    pub fn key(&self, i: usize) -> String {
        match (&self.key_field, self.records.get(i)) {
            (Some(k), Some(r)) => r.get(k).map(|v| text_of(v).into_owned()).unwrap_or_default(),
            _ => i.to_string(),
        }
    }

    /// The list's rows as [`crate::reorder`] reads them; none for a list that is not put in order.
    pub fn reorder_rows(&self) -> Option<Vec<crate::reorder::Row>> {
        let fields = self.reorder_fields.as_ref()?;
        let text = |r: &Record, field: &str| r.get(field).map(|v| text_of(v).into_owned()).filter(|t| !t.is_empty());
        Some(self.records.iter().enumerate().map(|(i, r)| crate::reorder::Row {
            block: text(r, &fields.block).unwrap_or_else(|| self.key(i)),
            group: text(r, &fields.group),
            is_movable: matches!(r.get(&fields.movable), Some(Record::Bool(true))),
        }).collect())
    }

    /// The rows that a reader does not count (a sidebar's headings), in order. `None` for a list
    /// that counts them all.
    pub fn uncounted(&self) -> Option<Vec<usize>> {
        let field = self.counted_field.as_deref()?;
        let is_counted = |r: &Record| matches!(r.get(field), Some(Record::Bool(true)));
        Some(self.records.iter().enumerate().filter(|(_, r)| !is_counted(r)).map(|(i, _)| i).collect())
    }

    /// The props of the template's node `t` for a record of this list ([`TNode::props_for`]), an
    /// icon with the drawing its record names.
    pub fn props_for(&self, t: &TNode, rec: &Record, now_ms: f64) -> Option<Props> {
        let mut p = t.props_for(rec, now_ms)?;
        let named = t.bind_glyph.as_ref().and_then(|e| drawing_named(&e.eval(rec, now_ms)));
        if let Some((d, _)) = named.and_then(|n| self.drawings.get(&n)) {
            p.glyph = Some(d.glyph.clone());
        }
        Some(p)
    }

    /// Replaces `delete` records from `start` with `insert` (a splice), whose icons are among
    /// `drawings`.
    pub fn splice(&mut self, start: usize, delete: usize, insert: Vec<Record>, drawings: &[Arc<Drawing>]) {
        self.version += 1;
        let start = start.min(self.records.len());
        let end = (start + delete).min(self.records.len());
        let n = insert.len();
        for record in &insert {
            fields_named(record).for_each(|id| hold(&mut self.pixels, id, || crate::image::pixels(id)));
            drawings_named(record).for_each(|n| hold(&mut self.drawings, n, || drawings.iter().find(|d| d.number == n).cloned()));
        }
        for record in self.records.splice(start..end, insert).collect::<Vec<_>>() {
            fields_named(&record).for_each(|id| let_go(&mut self.pixels, id));
            drawings_named(&record).for_each(|n| let_go(&mut self.drawings, n));
        }
        self.changed.splice(start..end, std::iter::repeat_n(self.version, n));
    }
}
