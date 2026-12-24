//! T1145's measure, a trial that never lands: an app's batches read and applied again, then every
//! row of its lists' templates filled from its record. The same source over the code before and after.
//!   replay FILE [ROUNDS]
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use kit_core::protocol::{Op, decode_batch_with};
use kit_core::styles::StyleTable;
use kit_core::template::{ListData, TNode};
use kit_core::tree::Tree;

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

fn fill(list: &ListData, t: &TNode, i: usize) -> usize {
    1 + if black_box(list.props_for(t, &list.records[i], 0.0)).is_some() { t.children.iter().map(|c| fill(list, c, i)).sum() } else { 0 }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let rounds: usize = args.get(2).and_then(|n| n.parse().ok()).unwrap_or(15);
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let lines: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix('A')).collect();
    let (mut read_all, mut read_records, mut apply, mut rows) = (vec![], vec![], vec![], vec![]);
    let mut said = String::new();
    for _ in 0..rounds {
        let at = live();
        let (mut table, mut tree) = (StyleTable::default(), Tree::default());
        let (mut a, mut r, mut p) = (0.0, 0.0, 0.0);
        for l in &lines {
            let t = Instant::now();
            let batch = decode_batch_with(&mut table, l).unwrap();
            let took = t.elapsed().as_secs_f64() * 1e3;
            a += took;
            if batch.ops.iter().any(|o| matches!(o, Op::Records { .. })) {
                r += took;
            }
            let t = Instant::now();
            for op in batch.ops {
                let _ = tree.apply(op);
            }
            p += t.elapsed().as_secs_f64() * 1e3;
        }
        let whole = live() - at;
        let (mut filled, mut nodes) = (0, 0);
        let t = Instant::now();
        for list in tree.lists.values() {
            let Some(t) = &list.template else { continue };
            for i in 0..list.records.len() {
                nodes += fill(list, t, i);
                filled += 1;
            }
        }
        rows.push(t.elapsed().as_secs_f64() * 1e6 / (filled.max(1) as f64));
        read_all.push(a);
        read_records.push(r);
        apply.push(p);
        let before = live();
        tree.lists.values_mut().for_each(|l| drop(std::mem::take(&mut l.records)));
        said = format!("{filled} records, {nodes} elements of rows; live {:.2} MB, of it the records {:.2} MB", whole as f64 / 1e6, (before - live()) as f64 / 1e6);
    }
    let mid = |v: &mut Vec<f64>| {
        v.sort_by(f64::total_cmp);
        format!("{:.2} (least {:.2})", v[v.len() / 2], v[0])
    };
    println!("read {} ms, batches with records {} ms, applied {} ms, a row filled {} us; {said}", mid(&mut read_all), mid(&mut read_records), mid(&mut apply), mid(&mut rows));
}
