//! The wire format (packages/rune-react/PROTOCOL.md): one JSON object per React commit.
//! Parsing runs on the JavaScript thread so the UI thread never parses JSON.
//! The op and prop shapes are the protocol's, as the Rune host's `tree.rs` reads them.

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::style::Style;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    View,
    Text,
    Input,
    Scroll,
    VList,
    Raw,
}

impl Kind {
    fn parse(s: &str) -> Option<Kind> {
        Some(match s {
            "view" => Kind::View,
            "text" => Kind::Text,
            "input" => Kind::Input,
            "scroll" => Kind::Scroll,
            "vlist" => Kind::VList,
            "raw" => Kind::Raw,
            _ => return None,
        })
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Bind {
    pub p: String,
    pub src: String,
    pub i: [f32; 2],
    pub o: [f32; 2],
    #[serde(default)]
    pub extend: bool,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct DragSpec {
    #[serde(default)]
    pub axis: String,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub spring: Option<[f32; 2]>,
}

#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Props {
    pub tw: Option<Style>,
    pub style: Option<Style>,
    pub id: Option<String>,
    pub role: Option<String>,
    pub label: Option<String>,
    pub checked: Option<bool>,
    pub disabled: bool,
    pub focusable: Option<bool>,
    pub ev: u32,
    pub text: Option<String>,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    pub secure: bool,
    pub multiline: bool,
    pub autofocus: bool,
    pub spring: Option<[f32; 2]>,
    pub matched: Option<String>,
    pub layout: bool,
    pub count: Option<usize>,
    pub estimate: Option<f32>,
    pub index: Option<usize>,
    pub scroll_value: Option<String>,
    pub bind: Option<Vec<Bind>>,
    pub drag: Option<DragSpec>,
    pub horizontal: bool,
    pub measure: Option<bool>,
}

pub const EV_PRESS: u32 = 1;
pub const EV_SUBMIT: u32 = 4;
pub const EV_FOCUS: u32 = 8;
pub const EV_HOVER: u32 = 16;
pub const EV_SCROLL: u32 = 32;
pub const EV_DPRESS: u32 = 64;

#[derive(Debug)]
pub enum Op {
    Create(u32, Kind, Map<String, Value>),
    Patch(u32, Map<String, Value>),
    Text(u32, String),
    Value(u32, String, u64),
    Insert(u32, u32, u32),
    Remove(u32, u32),
    Focus(u32),
    Blur,
    Scroll(u32, f32, f32),
}

pub struct Batch {
    pub seq: u64,
    pub notify: bool,
    pub ops: Vec<Op>,
}

fn num(v: &Value) -> Result<u32, String> {
    v.as_u64().map(|n| n as u32).ok_or_else(|| format!("expected an id, got {v}"))
}

pub fn parse_batch(s: &str) -> Result<Batch, String> {
    let v: Value = serde_json::from_str(s).map_err(|e| e.to_string())?;
    let seq = v.get("seq").and_then(Value::as_u64).unwrap_or(0);
    let notify = v.get("notify").and_then(Value::as_bool).unwrap_or(false);
    let Some(list) = v.get("ops").and_then(Value::as_array) else { return Err("no ops".into()) };
    let mut ops = Vec::with_capacity(list.len());
    for op in list {
        let a = op.as_array().ok_or("op is not an array")?;
        let tag = a.first().and_then(Value::as_str).ok_or("op without tag")?;
        let at = |i: usize| a.get(i).cloned().unwrap_or(Value::Null);
        let obj = |i: usize| match at(i) {
            Value::Object(m) => m,
            _ => Map::new(),
        };
        ops.push(match tag {
            "c" => Op::Create(num(&at(1))?, Kind::parse(at(2).as_str().unwrap_or("")).ok_or("bad kind")?, obj(3)),
            "u" => Op::Patch(num(&at(1))?, obj(2)),
            "t" => Op::Text(num(&at(1))?, at(2).as_str().unwrap_or("").to_string()),
            "v" => Op::Value(num(&at(1))?, at(2).as_str().unwrap_or("").to_string(), at(3).as_u64().unwrap_or(0)),
            "a" => Op::Insert(num(&at(1))?, num(&at(2))?, at(3).as_u64().unwrap_or(0) as u32),
            "d" => Op::Remove(num(&at(1))?, num(&at(2))?),
            "f" => Op::Focus(num(&at(1))?),
            "b" => Op::Blur,
            "s" => Op::Scroll(num(&at(1))?, at(2).as_f64().unwrap_or(0.0) as f32, at(3).as_f64().unwrap_or(0.0) as f32),
            t => return Err(format!("unknown op {t}")),
        });
    }
    Ok(Batch { seq, notify, ops })
}

pub fn decode(raw: &Map<String, Value>) -> Props {
    match serde_json::from_value::<Props>(Value::Object(raw.clone())) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("ownhost: bad props {e}: {}", Value::Object(raw.clone()));
            Props::default()
        }
    }
}
