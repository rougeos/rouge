//! T1100's count, a trial that never lands: batches as an app sent them are read and applied again,
//! as they are (`now`), without their class lists (`none`), and with each distinct class list read
//! once and held once (`once`), by turns. What each costs in time and in live bytes.
//!   replay FILE [ROUNDS]
use std::collections::HashMap;
use std::sync::Arc;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use kit_core::props::Props;
use kit_core::protocol::decode_batch_with;
use kit_core::styles::StyleTable;
use kit_core::tree::Tree;
use serde_json::{Map, Value};

struct Counted;
static LIVE: AtomicUsize = AtomicUsize::new(0);
/// What the C library sets aside for a piece of `n` bytes.
fn taken(n: usize) -> usize {
    ((n + 8 + 15) & !15).max(32)
}
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        LIVE.fetch_add(taken(l.size()), Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(taken(l.size()), Ordering::Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static ALLOCATOR: Counted = Counted;

fn live() -> usize {
    LIVE.load(Ordering::Relaxed)
}

/// A batch without its class lists, and the class lists it defines.
fn without(batch: &str) -> (String, Vec<String>) {
    let mut v: Value = serde_json::from_str(batch).unwrap();
    let mut defined = vec![];
    let ops = v["ops"].as_array_mut().unwrap();
    ops.retain_mut(|op| {
        let tag = op[0].as_str().unwrap().to_string();
        match tag.as_str() {
            "st" => {
                defined.push(op[2].to_string());
                return false;
            }
            "c" | "u" => {
                if let Some(props) = op.get_mut(if tag == "c" { 3 } else { 2 }).and_then(Value::as_object_mut) {
                    props.remove("tws");
                }
            }
            _ => {}
        }
        true
    });
    (v.to_string(), defined)
}

#[derive(Default, Clone, Debug)]
struct Cost {
    read: f64,
    applied: f64,
    live: usize,
}

struct Line {
    is_applied: bool,
    now: String,
    none: String,
    defined: Vec<String>,
    elements: usize,
}

fn play(lines: &[Line], way: &str) -> (Vec<Cost>, usize, [usize; 3]) {
    let start = live();
    let (mut table, mut tree, mut held, mut errors) = (StyleTable::default(), Tree::default(), vec![], 0);
    let mut out = Vec::with_capacity(lines.len());
    let own = live() - start;
    for l in lines {
        let text = if way == "now" { &l.now } else { &l.none };
        let t = Instant::now();
        let batch = decode_batch_with(&mut table, text);
        if way == "once" {
            for style in &l.defined {
                let sent: Value = serde_json::from_str(style).unwrap();
                let props: Map<String, Value> = [("tw".to_string(), sent)].into_iter().collect();
                let read = Props::decode(&props).ok().and_then(|p| p.tw);
                held.push((props, read));
            }
        }
        let read = t.elapsed().as_secs_f64() * 1e6;
        let mut applied = 0.0;
        match batch {
            Ok(b) if l.is_applied => {
                let t = Instant::now();
                for op in b.ops {
                    errors += tree.apply(op).is_err() as usize;
                }
                applied = t.elapsed().as_secs_f64() * 1e6;
            }
            Ok(b) => drop(black_box(b)),
            Err(_) => errors += 1,
        }
        out.push(Cost { read, applied, live: live() - start - own });
    }
    // What the parts of it weigh, by letting go of each.
    let at = live();
    drop(table);
    let of_table = at - live();
    let at = live();
    drop(held);
    let of_held = at - live();
    let at = live();
    drop(tree);
    (out, errors, [of_table, of_held, at - live()])
}

/// A value in a closer form: an object is its names, shared by all of the same names, and its values.
enum Close {
    Plain,
    Text(#[allow(dead_code)] Box<str>),
    List(#[allow(dead_code)] Box<[Close]>),
    Fields(#[allow(dead_code)] Arc<[Box<str>]>, #[allow(dead_code)] Box<[Close]>),
}
type Names = HashMap<Vec<String>, Arc<[Box<str>]>>;

fn close(v: &Value, names: &mut Names) -> Close {
    match v {
        Value::String(s) => Close::Text(s.as_str().into()),
        Value::Array(a) => Close::List(a.iter().map(|v| close(v, names)).collect()),
        Value::Object(o) => Close::Fields(names_of(o, names), o.values().map(|v| close(v, names)).collect()),
        _ => Close::Plain,
    }
}

fn names_of(o: &Map<String, Value>, names: &mut Names) -> Arc<[Box<str>]> {
    let key: Vec<String> = o.keys().cloned().collect();
    names.entry(key).or_insert_with_key(|k| k.iter().map(|n| n.as_str().into()).collect()).clone()
}

fn objects(v: &Value) -> usize {
    match v {
        Value::Array(a) => a.iter().map(objects).sum(),
        Value::Object(o) => 1 + o.values().map(objects).sum::<usize>(),
        _ => 0,
    }
}

/// What the values weigh as they are held now, and in the closer form.
fn weigh(what: &str, values: Vec<Value>) {
    let n = values.len();
    if n == 0 {
        return;
    }
    let (mut names, text, objects) = (Names::new(), values.iter().map(|v| v.to_string().len()).sum::<usize>(), values.iter().map(objects).sum::<usize>());
    let at = live();
    let closer: Vec<Close> = values.iter().map(|v| close(v, &mut names)).collect();
    let is_closer = live() - at;
    let at = live();
    drop(values);
    let is_now = at - live();
    println!("{what}: {n}, objects {objects}, as text {} KB, held {} KB, closer {} KB, shapes {}", text / 1024, is_now / 1024, is_closer / 1024, names.len());
    drop(closer);
}

/// What is kept of an app at its end, piece by piece.
fn pieces(lines: &[Line]) {
    let (mut table, mut tree) = (StyleTable::default(), Tree::default());
    for l in lines.iter().filter(|l| l.is_applied) {
        for op in decode_batch_with(&mut table, &l.now).unwrap().ops {
            let _ = tree.apply(op);
        }
    }
    let of = |keep: fn(&str) -> bool| tree.nodes.values().map(|n| Value::Object(n.raw.iter().filter(|(k, _)| keep(k)).map(|(k, v)| (k.clone(), v.clone())).collect())).collect::<Vec<_>>();
    weigh("sent props, all", of(|_| true));
    weigh("sent props, without class lists", of(|k| k != "tw"));
    weigh("sent props, without class lists and templates", of(|k| k != "tw" && k != "template"));
    weigh("records", tree.lists.values().flat_map(|l| l.records.iter().cloned()).collect());
    if let Some(r) = tree.lists.values().max_by_key(|l| l.records.len()).and_then(|l| l.records.get(1)) {
        println!("one record: {r}");
    }
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let rounds: usize = args.get(2).and_then(|n| n.parse().ok()).unwrap_or(15);
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let lines: Vec<Line> = text
        .lines()
        .map(|l| {
            let (none, defined) = without(&l[1..]);
            let v: Value = serde_json::from_str(&l[1..]).unwrap();
            let elements = v["ops"].as_array().unwrap().iter().filter(|o| o[0] == "c").count();
            Line { is_applied: l.starts_with('A'), now: l[1..].to_string(), none, defined, elements }
        })
        .collect();
    drop(text);
    pieces(&lines);
    let ways = ["now", "none", "once"];
    let mut costs: Vec<Vec<Vec<Cost>>> = vec![vec![]; 3];
    for round in 0..rounds {
        for i in 0..3 {
            let w = (i + round) % 3;
            let (c, errors, parts) = play(&lines, ways[w]);
            if round == 0 {
                println!("{}: {} errors; at the end, KB: table {}, held {}, tree {}", ways[w], errors, parts[0] / 1024, parts[1] / 1024, parts[2] / 1024);
            }
            costs[w].push(c);
        }
    }
    let of = |w: usize, i: usize, f: fn(&Cost) -> f64| median(costs[w].iter().map(|r| f(&r[i])).collect());
    println!("batches {}, elements made {}, class lists defined {}", lines.len(), lines.iter().map(|l| l.elements).sum::<usize>(), lines.iter().map(|l| l.defined.len()).sum::<usize>());
    println!("batch elements defined | read us now none once | applied us now none once | live KB now none once");
    for (i, l) in lines.iter().enumerate().filter(|(i, l)| *i == 0 || l.elements >= 100 || *i == lines.len() - 1) {
        let r = |f: fn(&Cost) -> f64| (0..3).map(|w| format!("{:.0}", of(w, i, f))).collect::<Vec<_>>().join(" ");
        println!("{i} {} {} | {} | {} | {}", l.elements, l.defined.len(), r(|c| c.read), r(|c| c.applied), r(|c| c.live as f64 / 1024.0));
    }
    for (w, way) in ways.iter().enumerate() {
        let total = median(costs[w].iter().map(|r| r.iter().map(|c| c.read + c.applied).sum()).collect());
        println!("all batches, {way}: {:.2} ms", total / 1000.0);
    }
}
