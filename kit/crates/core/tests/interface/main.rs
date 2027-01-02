//! The list of what an installed app's bundle relies on in the core: `packages/cli/interface/core.json`
//! (docs/interface-number.md). It is made here from the code, and held to it:
//!
//! - the props are asked of serde itself (`shapes.rs`);
//! - what serde cannot be asked has examples (`examples.rs`), and each name in the source must be
//!   in one (`source.rs`);
//! - every example is read by the code, and every key of it changes what is read;
//! - what the last published list of this number holds is still read.
//!
//! `KIT_INTERFACE=write cargo test -p kit-core --test interface` writes the file. A list with fewer
//! names than the one there is not written, unless `KIT_INTERFACE=fewer` says that is meant.

mod examples;
mod shapes;
mod source;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::rc::Rc;

use kit_core::props::Props;
use kit_core::protocol::{Request, decode_batch};
use kit_core::template::TNode;
use serde_json::{Map, Value, json};

const PROTOCOL: &str = include_str!("../../src/protocol.rs");
const SYSTEM_MENU: &str = include_str!("../../src/system_menu.rs");
const TEMPLATE: &str = include_str!("../../src/template.rs");
const RECONCILER: &str = include_str!("../../../../packages/react/src/reconciler.ts");

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../packages/cli/interface")
}

fn found() -> shapes::Found {
    let given = examples::opaque().into_iter().map(|o| (o.name.to_string(), o.examples)).collect();
    shapes::find::<Props>(shapes::Found::default(), &Rc::new(given))
}

fn sorted(names: impl IntoIterator<Item = String>) -> BTreeSet<String> {
    names.into_iter().collect()
}

/// Every key of every object in `v`.
fn keys(v: &Value, into: &mut BTreeSet<String>) {
    match v {
        Value::Object(m) => m.iter().for_each(|(k, v)| {
            into.insert(k.clone());
            keys(v, into);
        }),
        Value::Array(a) => a.iter().for_each(|v| keys(v, into)),
        _ => {}
    }
}

// Reading each kind of thing, as a text to compare.

fn read_props(v: &Value) -> Result<String, String> {
    Props::decode(v.as_object().ok_or("props are an object")?).map(|p| format!("{p:?}"))
}

fn read_batch(v: &Value) -> Result<String, String> {
    decode_batch(&v.to_string()).map(|b| format!("{b:?}"))
}

fn read_request(v: &Value) -> Result<String, String> {
    Request::decode(&v.to_string()).map(|r| format!("{r:?}"))
}

fn read_template(v: &Value) -> Result<String, String> {
    TNode::decode(v).map(|t| format!("{t:?}"))
}

type Read = fn(&Value) -> Result<String, String>;

/// Reads every example, and takes each key out of it in turn: one that changes nothing in any
/// example is a key the code does not read.
fn hold(what: &str, list: &[Value], read: Read, wrong: &mut Vec<String>) {
    let (mut used, mut idle) = (BTreeSet::new(), BTreeSet::new());
    for v in list {
        let whole = match read(v) {
            Ok(w) => w,
            Err(e) => {
                wrong.push(format!("{what}: {v} is not read: {e}"));
                continue;
            }
        };
        let mut paths = Vec::new();
        places(v, String::new(), &mut paths);
        for (at, key) in paths {
            let mut less = v.clone();
            less.pointer_mut(&at).and_then(Value::as_object_mut).unwrap().remove(&key);
            if read(&less).as_ref() == Ok(&whole) { idle.insert(key) } else { used.insert(key) };
        }
    }
    wrong.extend(idle.difference(&used).map(|k| format!("{what}: `{k}` is in an example, and the code does not read it")));
}

/// Each key, with the pointer to the object it is in.
fn places(v: &Value, at: String, into: &mut Vec<(String, String)>) {
    match v {
        Value::Object(m) => m.iter().for_each(|(k, v)| {
            into.push((at.clone(), k.clone()));
            places(v, format!("{at}/{}", k.replace('~', "~0").replace('/', "~1")), into);
        }),
        Value::Array(a) => a.iter().enumerate().for_each(|(i, v)| places(v, format!("{at}/{i}"), into)),
        _ => {}
    }
}

fn same(what: &str, code: BTreeSet<String>, listed: BTreeSet<String>, wrong: &mut Vec<String>) {
    wrong.extend(code.difference(&listed).map(|n| format!("{what}: the code knows `{n}`, and no example has it")));
    wrong.extend(listed.difference(&code).map(|n| format!("{what}: an example has `{n}`, and the code does not know it")));
}

fn knows(what: &str, code: impl IntoIterator<Item = String>, listed: &BTreeSet<String>, wrong: &mut Vec<String>) {
    wrong.extend(sorted(code).difference(listed).map(|n| format!("{what}: the code reads `{n}`, and no example has it")));
}

fn done(wrong: Vec<String>) {
    assert!(wrong.is_empty(), "\n{}\n", wrong.join("\n"));
}

fn event_values() -> Vec<Value> {
    examples::events().iter().map(|e| serde_json::from_str(&e.encode()).unwrap()).collect()
}

fn listen_bits() -> BTreeMap<String, u64> {
    let bits = source::block(PROTOCOL, "pub mod listen {");
    let bit = |l: &str| {
        let (name, value) = l.trim().strip_prefix("pub const ")?.split_once(": u32 = ")?;
        Some((name.to_lowercase(), value.trim_end_matches(';').parse().ok()?))
    };
    bits.lines().filter_map(bit).collect()
}

fn list() -> Value {
    let found = found();
    let mut fields = Map::new();
    for (ty, of) in &found.structs {
        let of = of.iter().map(|(n, f)| (n.clone(), json!(if f.must_be_there == Some(true) { format!("{}, needed", f.takes) } else { f.takes.clone() })));
        fields.insert(ty.clone(), Value::Object(of.collect()));
    }
    let words: usize = found.enums.values().map(BTreeMap::len).sum();
    let opaque: Map<String, Value> = examples::opaque().into_iter().map(|o| (o.name.to_string(), json!(o.examples))).collect();
    let mut events: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for e in event_values() {
        events.entry(e["t"].as_str().unwrap().into()).or_default().push(e);
    }
    let operations = sorted(source::arms(&source::block(PROTOCOL, "pub fn decode_batch_with")));
    let requests = sorted(source::arms(&source::block(PROTOCOL, "impl Request {")));
    let kinds = sorted(source::arms(&source::block(PROTOCOL, "impl Kind {")));
    let listen = listen_bits();
    json!({
        "about": "Made from the code by kit/crates/core/tests/interface (KIT_INTERFACE=write); docs/interface-number.md. Never by hand.",
        "counts": {
            "events": events.len(),
            "examples": opaque.values().map(|e| e.as_array().unwrap().len()).sum::<usize>(),
            "fields": found.structs.values().map(BTreeMap::len).sum::<usize>(),
            "kinds": kinds.len(),
            "listen": listen.len(),
            "operations": operations.len(),
            "requests": requests.len(),
            "words": words,
        },
        "props": "props::Props",
        "fields": fields,
        "words": found.enums,
        "texts": examples::TEXTS.iter().filter(|(_, w)| !w.is_empty()).map(|(p, w)| (p.to_string(), json!(w))).collect::<Map<_, _>>(),
        "examples": opaque,
        "kinds": kinds,
        "listen": listen,
        "operations": operations,
        "batches": examples::batches(),
        "requests": examples::requests(),
        "templates": examples::templates(),
        "events": events,
    })
}

/// One line a name, so that a change reads as one line of a diff.
fn lines(v: &Value, depth: usize, out: &mut String) {
    let pad = "  ".repeat(depth + 1);
    let end = "  ".repeat(depth);
    match v {
        Value::Object(m) if depth < 3 && !m.is_empty() => {
            out.push_str("{\n");
            for (i, (k, v)) in m.iter().enumerate() {
                out.push_str(&format!("{pad}{}: ", json!(k)));
                lines(v, depth + 1, out);
                out.push_str(if i + 1 < m.len() { ",\n" } else { "\n" });
            }
            out.push_str(&format!("{end}}}"));
        }
        // Whole examples, one a line.
        Value::Array(a) if a.iter().any(|v| v.is_object()) => {
            out.push_str("[\n");
            for (i, v) in a.iter().enumerate() {
                out.push_str(&format!("{pad}{v}{}", if i + 1 < a.len() { ",\n" } else { "\n" }));
            }
            out.push_str(&format!("{end}]"));
        }
        v => out.push_str(&v.to_string()),
    }
}

#[test]
fn the_list_is_the_code() {
    let new = list();
    let mut text = String::new();
    lines(&new, 0, &mut text);
    text.push('\n');
    assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), new);
    let path = folder().join("core.json");
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let mode = std::env::var("KIT_INTERFACE").unwrap_or_default();
    if mode == "write" || mode == "fewer" {
        let was: Value = serde_json::from_str(&old).unwrap_or_default();
        let fewer: Vec<_> = new["counts"].as_object().unwrap().iter().filter(|(k, n)| was["counts"][k.as_str()].as_u64() > n.as_u64()).map(|(k, n)| format!("{k}: {n}, {} before", was["counts"][k.as_str()])).collect();
        assert!(mode == "fewer" || fewer.is_empty(), "the list became shorter ({}): KIT_INTERFACE=fewer if that is meant", fewer.join("; "));
        // A job on another machine hands the list back this way: only one that was asked for, and is not
        // short, so that a run with a fault put in leaves none to commit.
        if let Some(files) = std::env::var_os("KIT_JOB_FILES") {
            std::fs::write(PathBuf::from(files).join("core.json"), &text).unwrap();
        }
        std::fs::write(&path, text).unwrap();
        return;
    }
    if old != text {
        let bare = |t: &str| t.lines().map(|l| l.trim_end_matches(',').to_string()).collect::<Vec<_>>();
        let (was, is) = (bare(&old), bare(&text));
        let only = |a: &[String], b: &[String], sign| a.iter().filter(|l| !b.contains(l)).map(|l| format!("{sign} {}", l.trim())).collect::<Vec<_>>();
        let diff = [only(&was, &is, "-"), only(&is, &was, "+")].concat();
        panic!("kit/packages/cli/interface/core.json is not what the code takes and tells:\n{}\nKIT_INTERFACE=write cargo test -p kit-core --test interface writes it (docs/interface-number.md)", diff.join("\n"));
    }
}

#[test]
fn nothing_in_the_props_is_hidden() {
    let found = found();
    let mut wrong: Vec<String> = found.unread.iter().map(|(p, why)| format!("{p} was not read: {why}")).collect();
    // Met and listed are the same types: none without examples, none that is gone.
    same("the types that read themselves", found.opaque.keys().cloned().collect(), sorted(examples::opaque().iter().map(|o| o.name.to_string())), &mut wrong);
    let mut texts = BTreeSet::new();
    for (ty, of) in &found.structs {
        for (name, f) in of {
            if f.must_be_there.is_none() {
                wrong.push(format!("{ty}.{name}: whether it must be there was not found"));
            }
            if f.takes.is_empty() {
                wrong.push(format!("{ty}.{name}: what it takes was not found"));
            }
            if f.takes.contains("text") {
                texts.insert(format!("{ty}.{name}"));
            }
        }
    }
    for (ty, words) in &found.enums {
        texts.extend(words.iter().filter(|(_, holds)| holds.contains("text")).map(|(w, _)| format!("{ty}.{w}")));
    }
    same("the places that take a text", texts, sorted(examples::TEXTS.iter().map(|(p, _)| p.to_string())), &mut wrong);
    done(wrong);
}

#[test]
fn every_type_that_reads_itself_is_held_to_its_examples() {
    let mut wrong = Vec::new();
    for o in examples::opaque() {
        let props: Vec<Value> = o.examples.iter().map(|e| (o.within)(e.clone())).collect();
        hold(o.name, &props, read_props, &mut wrong);
        // A value that means nothing may be read as something: each example must be more than that.
        let nothing = read_props(&(o.within)(json!("\u{1}")));
        for (e, p) in o.examples.iter().zip(&props) {
            if nothing.is_ok() && read_props(p) == nothing {
                wrong.push(format!("{}: {e} is read as a word the code does not know", o.name));
            }
        }
        let text = json!(o.examples).to_string();
        for (file, start) in &o.source {
            let block = source::block(file, start);
            let names = source::literals(&block).into_iter().chain(source::declared(&block));
            wrong.extend(sorted(names).iter().filter(|n| !text.contains(&format!("\"{n}"))).map(|n| format!("{}: the code knows `{n}` ({start:?}), and no example has it", o.name)));
        }
    }
    done(wrong);
}

#[test]
fn every_operation_and_every_part_of_a_batch_has_its_example() {
    let mut wrong = Vec::new();
    let batches = examples::batches();
    hold("a batch", &batches, read_batch, &mut wrong);
    let ops: Vec<&Value> = batches.iter().flat_map(|b| b["ops"].as_array().unwrap()).collect();
    let block = source::block(PROTOCOL, "pub fn decode_batch_with");
    same("the operations", sorted(source::arms(&block)), ops.iter().map(|o| o[0].as_str().unwrap().to_string()).collect(), &mut wrong);
    let kinds = ops.iter().filter(|o| o[0] == "c").map(|o| o[2].as_str().unwrap().to_string()).collect();
    same("the kinds", sorted(source::arms(&source::block(PROTOCOL, "impl Kind {"))), kinds, &mut wrong);
    let own = batches.iter().flat_map(|b| b.as_object().unwrap().keys().cloned()).collect();
    let read = [source::named_by(&block, &["v.get(\""]), source::named_by(&source::block(PROTOCOL, "impl<'de> Visitor<'de> for ReadBatch"), &["key == \""])].concat();
    same("a batch's own fields", sorted(read), own, &mut wrong);
    let mut all = BTreeSet::new();
    batches.iter().for_each(|b| keys(b, &mut all));
    knows("a batch's sizes", source::named_by(&source::block(PROTOCOL, "fn content_size("), &["v.get(\""]), &all, &mut wrong);
    done(wrong);
}

#[test]
fn every_request_has_its_example() {
    let mut wrong = Vec::new();
    let requests = examples::requests();
    hold("a request", &requests, read_request, &mut wrong);
    let block = source::block(PROTOCOL, "impl Request {");
    same("the requests", sorted(source::arms(&block)), requests.iter().map(|r| r["op"].as_str().unwrap().to_string()).collect(), &mut wrong);
    let mut all = BTreeSet::new();
    requests.iter().for_each(|r| keys(r, &mut all));
    knows("a request", source::named_by(&block, &["v.get(\""]), &all, &mut wrong);
    let menu = SYSTEM_MENU.split("#[cfg(test)]").next().unwrap();
    knows("a menu of the system", source::named_by(menu, &["v.get(\"", "is(\"", "points(\""]), &all, &mut wrong);
    done(wrong);
}

#[test]
fn every_part_of_a_template_has_its_example() {
    let mut wrong = Vec::new();
    let templates = examples::templates();
    hold("a template", &templates, read_template, &mut wrong);
    let mut all = BTreeSet::new();
    templates.iter().for_each(|t| keys(t, &mut all));
    let expr = source::block(TEMPLATE, "impl Expr {");
    let decode = &expr[..expr.find("pub fn eval").expect("Expr::eval after Expr::decode")];
    knows("an expression", source::named_by(decode, &["m.get(\"", "s(\"", "sub(\""]), &all, &mut wrong);
    let text = json!(templates).to_string();
    let formats = decode.lines().filter(|l| l.contains("=> Format::")).flat_map(source::literals);
    wrong.extend(formats.filter(|f| !text.contains(&format!("\"{f}\""))).map(|f| format!("a template: the code knows the format `{f}`, and no example has it")));
    let node = source::block(TEMPLATE, "    pub fn read(v: &Value, unread");
    knows("a template's node", source::named_by(&node, &["b(\"", "action(\"", "w.on.get(\""]), &all, &mut wrong);
    knows("a template's node", source::declared(&source::block(TEMPLATE, "struct Wire {")), &all, &mut wrong);
    knows("a template's styles", source::declared(&source::block(TEMPLATE, "struct WireCase {")), &all, &mut wrong);
    done(wrong);
}

#[test]
fn every_event_has_its_example() {
    let mut wrong = Vec::new();
    let block = source::block(PROTOCOL, "pub enum Event {");
    let code = block.lines().filter_map(|l| l.strip_prefix("    #[serde(rename = \"")).filter_map(|l| l.split('"').next()).map(str::to_string);
    same("the events", sorted(code), event_values().iter().map(|e| e["t"].as_str().unwrap().to_string()).collect(), &mut wrong);
    assert!(listen_bits().len() >= 20, "the `listen` bits were not read from the source");
    done(wrong);
}

/// Two events on one bit would each be sent to a node that listens for the other, and a list of bits
/// by name does not show it. A reconciler's number that differs from the constant's is the same fault.
#[test]
fn each_listen_bit_is_one_event_s() {
    let mut wrong = Vec::new();
    let mut taken = BTreeMap::new();
    for (name, bit) in &listen_bits() {
        if !bit.is_power_of_two() {
            wrong.push(format!("listen::{name} is {bit}, which is not one bit"));
        }
        if let Some(other) = taken.insert(*bit, name.clone()) {
            wrong.push(format!("listen::{other} and listen::{name} are both {bit}"));
        }
    }
    // The reconciler's prop, and the constant it sets where the names differ.
    let other_names = [
        ("onChangeText", "input"), ("onChange", "input"), ("onBlur", "focus"), ("onHoverChange", "hover"),
        ("onHoverIn", "hover"), ("onHoverOut", "hover"), ("onKeyDown", "key"), ("onContextMenu", "context"),
        ("onPointerMove", "pointer"), ("onSelectionChange", "selection"), ("onOfferStart", "offer_drag"),
        ("onOfferEnd", "offer_drag"), ("onTextTopChange", "text_top"), ("onUnusedKey", "focus"),
    ];
    let start = RECONCILER.find("const EV: ").expect("the reconciler's table of events");
    let table = &RECONCILER[start..start + RECONCILER[start..].find("\n];").expect("its end")];
    let mut given = BTreeSet::new();
    for pair in table.split("[\"").skip(1) {
        let (prop, rest) = pair.split_once('"').expect("a prop's name");
        let number: u64 = rest.trim_start_matches([',', ' ']).split(']').next().and_then(|n| n.parse().ok()).expect("its bit");
        let name = other_names.iter().find(|(p, _)| *p == prop).map_or_else(
            || prop.trim_start_matches("on").chars().enumerate().map(|(i, c)| if c.is_uppercase() && i > 0 { format!("_{}", c.to_lowercase()) } else { c.to_lowercase().to_string() }).collect(),
            |(_, name)| name.to_string(),
        );
        match listen_bits().get(&name) {
            Some(bit) if *bit == number => _ = given.insert(name),
            Some(bit) => wrong.push(format!("{prop}: the reconciler says {number}, listen::{name} is {bit}")),
            None => wrong.push(format!("{prop}: no constant of `listen` is named for it ({name})")),
        }
    }
    // Set by no prop.
    let by_no_prop = ["measure"];
    for name in listen_bits().keys().filter(|name| !given.contains(*name) && !by_no_prop.contains(&name.as_str())) {
        wrong.push(format!("listen::{name}: the reconciler's table has no prop for it"));
    }
    done(wrong);
}

/// What was published under this number and is still in use: read by today's code. The rest of the
/// comparison (names, types, events) needs no code and is `packages/cli/interface/compare.mjs`.
#[test]
fn what_was_published_is_still_read() {
    let version: Value = serde_json::from_str(&std::fs::read_to_string(folder().join("version.json")).unwrap()).unwrap();
    let number = version["version"].as_str().and_then(|v| v.split('.').next()).expect("a version");
    let Ok(text) = std::fs::read_to_string(folder().join("published").join(number).join("core.json")) else {
        return; // Nothing is published yet.
    };
    let was: Value = serde_json::from_str(&text).unwrap();
    let mut wrong = Vec::new();
    let of = |k: &str| was[k].as_array().cloned().unwrap_or_default();
    hold("a published batch", &of("batches"), read_batch, &mut wrong);
    hold("a published request", &of("requests"), read_request, &mut wrong);
    hold("a published template", &of("templates"), read_template, &mut wrong);
    let now = examples::opaque();
    for (name, list) in was["examples"].as_object().unwrap() {
        // One that is gone is seen by the comparison of the two lists.
        let Some(o) = now.iter().find(|o| o.name == name) else { continue };
        let props: Vec<Value> = list.as_array().unwrap().iter().map(|e| (o.within)(e.clone())).collect();
        hold(&format!("published {name}"), &props, read_props, &mut wrong);
        let nothing = read_props(&(o.within)(json!("\u{1}")));
        wrong.extend(props.iter().filter(|p| nothing.is_ok() && read_props(p) == nothing).map(|p| format!("published {name}: {p} means nothing any more")));
    }
    done(wrong);
}
