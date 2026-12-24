//! T1100's count, a trial that never lands: batches as an app sent them are read and applied again,
//! as they are (`now`), without their class lists (`none`), and with each distinct class list read
//! once and held once (`once`), by turns. What each costs in time and in live bytes.
//!   replay FILE [ROUNDS]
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
