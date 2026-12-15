//! The retained tree React drives, and the patch operations it applies.
//!
//! Design after Rune's `rune-embed` crate (a flat node-id store with incremental patches, subtree
//! versions for memoisation, and sequence-fenced controlled inputs), rewritten here so we can add
//! the motion, paint, binding and list properties it lacks without patching Rune. Nothing in it
//! reaches into Rune internals; it only uses public builders.
//!
//! Wire format (one JSON object per React commit; see packages/rune-react/PROTOCOL.md):
//!   {"seq": N, "notify": bool, "ops": [op, ...]}
//!   ["c", id, kind, props]        create a detached node (kind: view text input scroll vlist raw)
//!   ["u", id, {prop: value|null}] patch props (null removes)
//!   ["t", id, text]               set a raw text node's text
//!   ["v", id, value, ackSeq]      set a controlled input's value unless the user typed since ackSeq
//!   ["a", parent, child, before]  insert or move child before `before` (0 = append); parent 0 = root
//!   ["d", parent, child]          remove child and delete its subtree
//!   ["f", id] / ["b"]             focus / blur
//!   ["s", id, x, y]               scroll a scroll view to (x, y)

use std::collections::HashMap;

use rune::{TextEdit, Tx};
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

/// A binding from a named shared value (a scroll offset or a drag) to one property, evaluated
/// in Rust on every frame the source moves: no view run and no JavaScript.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Bind {
    /// opacity | x | y | scale | rotate | blur
    pub p: String,
    /// The shared value's name.
    pub src: String,
    pub i: [f32; 2],
    pub o: [f32; 2],
    #[serde(default)]
    pub extend: bool,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct DragSpec {
    /// "x" | "y" | "xy"
    #[serde(default)]
    pub axis: String,
    /// Shared value name the drag publishes (its x travel), so other elements can bind to it.
    #[serde(default)]
    pub value: Option<String>,
    /// Spring back to rest on release: [duration, bounce].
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
    /// Event listeners present: press 1, input 2, submit 4, focus 8, hover 16, scroll 32, dpress 64.
    pub ev: u32,
    pub text: Option<String>,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    pub secure: bool,
    pub multiline: bool,
    pub autofocus: bool,
    // Motion props (in addition to classes)
    pub spring: Option<[f32; 2]>,
    pub matched: Option<String>,
    pub layout: bool,
    // Virtual list
    pub count: Option<usize>,
    pub estimate: Option<f32>,
    pub index: Option<usize>,
    // UI-thread bindings (Q74)
    pub scroll_value: Option<String>,
    pub bind: Option<Vec<Bind>>,
    pub drag: Option<DragSpec>,
    pub horizontal: bool,
}

pub struct Node {
    pub kind: Kind,
    pub raw: Map<String, Value>,
    pub props: Props,
    pub parent: u32,
    pub children: Vec<u32>,
    /// Bumped (to the store's revision) when this node or a descendant changes.
    pub ver: u64,
    pub inputs_below: u32,
    pub key: String,
}

pub struct Input {
    pub edit: TextEdit,
    /// Bumped on every user edit; the script echoes it back so stale values are ignored.
    pub seq: u64,
}

pub enum TxCmd {
    Focus(String),
    Blur,
    ScrollTo(String, f32, f32),
}

#[derive(Default)]
pub struct Tree {
    pub nodes: HashMap<u32, Node>,
    pub root: Vec<u32>,
    pub root_ver: u64,
    pub inputs: HashMap<u32, Input>,
    pub rev: u64,
    pub tx_cmds: Vec<TxCmd>,
}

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

/// Parses one commit. Runs on the JavaScript thread, so the UI thread never parses JSON.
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
        let obj = |i: usize| match at(i) { Value::Object(m) => m, _ => Map::new() };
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

fn decode(raw: &Map<String, Value>) -> Props {
    match serde_json::from_value::<Props>(Value::Object(raw.clone())) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("rune-react: bad props {e}: {}", Value::Object(raw.clone()));
            Props::default()
        }
    }
}

impl Tree {
    fn bump(&mut self, mut id: u32) {
        self.rev += 1;
        let rev = self.rev;
        while id != 0 {
            let Some(n) = self.nodes.get_mut(&id) else { break };
            n.ver = rev;
            id = n.parent;
        }
        self.root_ver = rev;
    }

    fn add_inputs(&mut self, mut id: u32, delta: i64) {
        while id != 0 {
            let Some(n) = self.nodes.get_mut(&id) else { break };
            n.inputs_below = (n.inputs_below as i64 + delta).max(0) as u32;
            id = n.parent;
        }
    }

    fn key_for(id: u32, p: &Props) -> String {
        p.id.clone().unwrap_or_else(|| format!("n{id}"))
    }

    fn detach(&mut self, child: u32) {
        let Some(n) = self.nodes.get(&child) else { return };
        let (parent, inputs) = (n.parent, n.inputs_below);
        if parent == 0 {
            self.root.retain(|c| *c != child);
        } else if let Some(p) = self.nodes.get_mut(&parent) {
            p.children.retain(|c| *c != child);
        }
        if parent != 0 {
            self.add_inputs(parent, -(inputs as i64));
            self.bump(parent);
        } else {
            self.bump(0);
        }
        if let Some(n) = self.nodes.get_mut(&child) { n.parent = 0 }
    }

    fn delete(&mut self, id: u32) {
        if let Some(n) = self.nodes.remove(&id) {
            self.inputs.remove(&id);
            for c in n.children { self.delete(c) }
        }
    }

    /// Applies one op. Returns whether the view must re-run.
    pub fn apply(&mut self, op: Op) -> Result<bool, String> {
        match op {
            Op::Create(id, kind, raw) => {
                let props = decode(&raw);
                let key = Self::key_for(id, &props);
                if kind == Kind::Input {
                    let mut edit = TextEdit::new(props.value.as_deref().unwrap_or(""));
                    edit.set_single_line(!props.multiline);
                    edit.set_secure(props.secure);
                    self.inputs.insert(id, Input { edit, seq: 0 });
                }
                self.rev += 1;
                let inputs_below = (kind == Kind::Input) as u32;
                self.nodes.insert(id, Node { kind, raw, props, parent: 0, children: vec![], ver: self.rev, inputs_below, key });
                Ok(false)
            }
            Op::Patch(id, patch) => {
                let n = self.nodes.get_mut(&id).ok_or_else(|| format!("patch: unknown node {id}"))?;
                for (k, v) in patch {
                    if v.is_null() { n.raw.remove(&k); } else { n.raw.insert(k, v); }
                }
                n.props = decode(&n.raw);
                n.key = Self::key_for(id, &n.props);
                if n.kind == Kind::Input && let Some(i) = self.inputs.get_mut(&id) {
                    i.edit.set_secure(n.props.secure);
                    i.edit.set_single_line(!n.props.multiline);
                }
                self.bump(id);
                Ok(true)
            }
            Op::Text(id, text) => {
                let n = self.nodes.get_mut(&id).ok_or_else(|| format!("text: unknown node {id}"))?;
                n.props.text = Some(text.clone());
                n.raw.insert("text".into(), Value::String(text));
                self.bump(id);
                Ok(true)
            }
            Op::Value(id, value, ack) => {
                let i = self.inputs.get_mut(&id).ok_or_else(|| format!("value: not an input {id}"))?;
                // The user typed after the script's render started: its value is stale.
                if ack < i.seq || i.edit.text == value { return Ok(false) }
                i.edit.replace_text(&value);
                self.bump(id);
                Ok(true)
            }
            Op::Insert(parent, child, before) => {
                if !self.nodes.contains_key(&child) { return Err(format!("insert: unknown child {child}")) }
                let attached = self.nodes[&child].parent != 0 || self.root.contains(&child);
                if attached { self.detach(child) }
                let inputs = self.nodes[&child].inputs_below;
                let list = if parent == 0 { &mut self.root } else {
                    &mut self.nodes.get_mut(&parent).ok_or_else(|| format!("insert: unknown parent {parent}"))?.children
                };
                let at = if before == 0 { list.len() } else { list.iter().position(|c| *c == before).unwrap_or(list.len()) };
                list.insert(at, child);
                self.nodes.get_mut(&child).unwrap().parent = parent;
                if parent != 0 { self.add_inputs(parent, inputs as i64) }
                self.bump(parent);
                Ok(true)
            }
            Op::Remove(_parent, child) => {
                self.detach(child);
                self.delete(child);
                Ok(true)
            }
            Op::Focus(id) => {
                if let Some(n) = self.nodes.get(&id) { self.tx_cmds.push(TxCmd::Focus(n.key.clone())) }
                Ok(false)
            }
            Op::Blur => { self.tx_cmds.push(TxCmd::Blur); Ok(false) }
            Op::Scroll(id, x, y) => {
                if let Some(n) = self.nodes.get(&id) { self.tx_cmds.push(TxCmd::ScrollTo(n.key.clone(), x, y)) }
                Ok(false)
            }
        }
    }

    pub fn flush_tx(&mut self, tx: &mut Tx) {
        for c in self.tx_cmds.drain(..) {
            match c {
                TxCmd::Focus(k) => tx.focus(k, true),
                TxCmd::Blur => tx.blur(),
                TxCmd::ScrollTo(k, x, y) => tx.scroll_to(k, x, y),
            }
        }
    }

    /// A user edit: bump the field's sequence number and report it.
    pub fn input_changed(&mut self, id: u32) -> Option<(String, u64)> {
        let i = self.inputs.get_mut(&id)?;
        i.seq += 1;
        let out = (i.edit.text.clone(), i.seq);
        self.bump(id);
        Some(out)
    }
}
