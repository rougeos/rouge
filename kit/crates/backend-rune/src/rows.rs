//! Rows of virtual lists: synchronous supply, and the probe that tells which row slots each
//! presented frame showed empty (`docs/lists.md`).
//!
//! **Supply (D70: a frame never shows a slot that should have content and does not).** The
//! renderer builds a list's rows during layout, on this thread, by index. When the core has no
//! row for an index, the frame does not draw an empty slot: it asks the interface for the rows
//! around it (`Event::Rows`) and waits until the batch that answers arrives. That batch is also
//! queued for the next frame as every batch is; this frame cannot change the tree in the middle
//! of layout, so it builds the rows it needs from the batches not yet applied, kept in a small
//! tree of their own ([`Late`]), which is dropped once the real tree has caught up. The wait has
//! a watchdog (`KIT_ROWS_WAIT_MS`, default 1000 ms): past it the list stops waiting and the
//! window is drawn busy (busy.rs) until the interface answers again. With the app's JavaScript
//! on this thread (an option; a worker is the default, `docs/threads.md`) `rows` is answered inside
//! the call that emits it, and there is nothing to wait for.
//!
//! **Probe.** For each list the drawing thread knows its offset and viewport (from the scroll
//! callback, called in every frame that scrolls, before the frame draws) and which rows were last
//! built empty. After each presented frame, while recording, the frame's empty visible slots are
//! counted. The inspect interface reads it (`lists`).

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use kit_core::NodeId;
use kit_core::bindings::{visible_range, visible_rows};
use kit_core::protocol::{Batch, Event, Kind, Op};
use kit_core::style::{Env, Inherited};
use rune::{El, Tx, el};
use serde_json::{Value, json};

use crate::host::Slot;
use crate::view::{Host, build};
use crate::{emit, now_ms};

// ---------------------------------------------------------------------------------------------
// Batches submitted but not yet applied, shared with the interface's thread

struct Inbox {
    pending: VecDeque<Arc<Batch>>,
    /// The highest request number an applied or pending batch answered.
    answered: u64,
}

static INBOX: (Mutex<Inbox>, Condvar) = (Mutex::new(Inbox { pending: VecDeque::new(), answered: 0 }), Condvar::new());

/// The interface submitted a batch (its thread). Kept until the drawing thread applies it, so a
/// frame that waits for rows can see it first.
pub fn submitted(b: Arc<Batch>) {
    let (m, c) = &INBOX;
    let mut i = m.lock().unwrap();
    if let Some(a) = b.answers {
        i.answered = i.answered.max(a);
    }
    i.pending.push_back(b);
    drop(i);
    c.notify_all();
}

/// The drawing thread is about to apply batch `seq`: it leaves the pending queue (so the caller
/// holds the only reference and can take the batch without a copy).
pub fn applying(seq: u64) {
    let mut i = INBOX.0.lock().unwrap();
    while i.pending.front().is_some_and(|b| b.seq <= seq) {
        i.pending.pop_front();
    }
}

/// The drawing thread applied batch `seq`: rows built ahead from it are in the tree now.
pub fn applied(seq: u64) {
    LATE.with(|l| {
        let mut l = l.borrow_mut();
        if l.as_ref().is_some_and(|x| x.upto <= seq) {
            *l = None;
        }
    });
    let mut p = PROBE.lock().unwrap();
    if p.recording {
        p.applied.insert(seq, now_ms());
    }
}

// ---------------------------------------------------------------------------------------------
// Rows built from batches not yet applied

/// The pending batches applied, in order, to a tree of their own; only new rows are read from it.
struct Late {
    host: Host,
    /// The last batch applied here.
    upto: u64,
    /// (list, row index) -> the row's node in `host.tree`.
    rows: HashMap<(NodeId, usize), NodeId>,
}

thread_local! {
    static LATE: RefCell<Option<Late>> = const { RefCell::new(None) };
    static LISTS: RefCell<HashMap<NodeId, ListState>> = RefCell::new(HashMap::new());
    static NEXT_REQ: Cell<u64> = const { Cell::new(0) };
    /// Lists that stopped waiting (the watchdog fired) until the interface answers again.
    static BUSY: RefCell<HashMap<NodeId, u64>> = RefCell::new(HashMap::new());
}

/// Deleted lists take their scroll state with them (host.rs).
pub(crate) fn forget_deleted(gone: &[NodeId]) {
    LISTS.with(|l| {
        let mut l = l.borrow_mut();
        for id in gone {
            l.remove(id);
        }
    });
    BUSY.with(|b| {
        let mut b = b.borrow_mut();
        for id in gone {
            b.remove(id);
        }
    });
}

/// The rows' tables, for the inspect interface's `memory` (T541).
pub(crate) fn counts() -> serde_json::Value {
    let late = LATE.with(|l| l.borrow().as_ref().map(|l| (l.host.tree().nodes.len(), l.rows.len())));
    serde_json::json!({
        "lists": LISTS.with(|l| l.borrow().len()),
        "busy": BUSY.with(|b| b.borrow().len()),
        "late_nodes": late.map(|l| l.0),
        "late_rows": late.map(|l| l.1),
    })
}

/// Applies the pending batches the late tree has not seen. `lists` tells which parents are
/// virtual lists in the real tree, so an insert into one records a row instead of failing.
fn catch_up(real: &Host) {
    let fresh: Vec<Arc<Batch>> = {
        let i = INBOX.0.lock().unwrap();
        let upto = LATE.with(|l| l.borrow().as_ref().map_or(0, |x| x.upto));
        i.pending.iter().filter(|b| b.seq > upto).cloned().collect()
    };
    if fresh.is_empty() {
        return;
    }
    LATE.with(|l| {
        let mut l = l.borrow_mut();
        let late = l.get_or_insert_with(|| Late { host: Host::default(), upto: 0, rows: HashMap::new() });
        for b in fresh {
            for op in &b.ops {
                match op {
                    Op::Insert { parent, child, .. } if is_list(real, &late.host, *parent) => {
                        if let Some(ix) = late.host.tree().nodes.get(child).and_then(|n| n.props.index) {
                            late.rows.insert((*parent, ix), *child);
                        }
                    }
                    Op::Remove { parent, child } if is_list(real, &late.host, *parent) => {
                        late.rows.retain(|_, c| c != child);
                    }
                    op => {
                        let _ = late.host.tree_mut().apply(op.clone());
                    }
                }
            }
            let mut tree = late.host.tree_mut();
            tree.take_effects();
            tree.take_warnings();
            drop(tree);
            late.upto = b.seq;
        }
    });
}

fn is_list(real: &Host, late: &Host, id: NodeId) -> bool {
    let k = |h: &Host| h.tree().nodes.get(&id).map(|n| matches!(n.kind, Kind::VList | Kind::TList));
    k(real).or_else(|| k(late)).unwrap_or(false)
}

fn late_row(list: NodeId, i: usize) -> Option<NodeId> {
    LATE.with(|l| l.borrow().as_ref().and_then(|x| x.rows.get(&(list, i)).copied()))
}

/// The key of row `i` of `list` for the renderer (kit-core's `row_keys.rs`): the same whether the row
/// is mounted or not, so that a scroll changes none.
pub fn key(h: &Host, list: NodeId, i: usize) -> String {
    asked_key(list);
    match h.tree().row_key(list, i) {
        (born, 0) => format!("p{list}-{born}"),
        (born, n) => format!("p{list}-{born}.{n}"),
    }
}

/// The renderer asked for a row's key: counted for the list (`lists`), since asking for every row's
/// again is work a scroll must not cause.
pub(crate) fn asked_key(list: NodeId) {
    LISTS.with(|l| l.borrow_mut().entry(list).or_default().keys += 1);
}

/// What the renderer keeps by a row's key that must not pass to another row at its place, read
/// before a batch is applied. Without it the renderer would go on asking for a row that has gone,
/// and the list would ask the app for it and wait.
pub(crate) struct Held {
    /// There is a text selection, whose ends are kept by their rows' keys.
    all: bool,
    /// The rows around the element with the focus.
    focused: Vec<NodeId>,
}

pub(crate) fn held(h: &Host, tx: &Tx) -> Held {
    let all = tx.text_selection().is_some();
    let mut focused = Vec::new();
    if let Some(key) = tx.focused() {
        let tree = h.tree();
        // A row's own element goes by the row's key, what is inside it by its node's.
        let row_key = key.strip_prefix('p').and_then(|k| k.split_once('-')).and_then(|(list, k)| {
            let (born, n) = k.split_once('.').unwrap_or((k, "0"));
            tree.row_with_key(list.parse().ok()?, (born.parse().ok()?, n.parse().ok()?))
        });
        let mut at = row_key.or_else(|| tree.find_key_in(h.root, key));
        while let Some((id, n)) = at.and_then(|id| Some((id, tree.nodes.get(&id)?))) {
            if tree.nodes.get(&n.parent).is_some_and(|p| p.kind == Kind::VList) {
                focused.push(id);
            }
            at = Some(n.parent);
        }
    }
    Held { all, focused }
}

/// A batch was applied: the lists' row keys are worked out again. A list drawn by another state
/// (a further window, a shell surface, a popup) has its focus and selection there, out of this
/// one's sight, so every row that goes from it gives its key up.
pub(crate) fn settle(h: &Host, held: Held) {
    let tree = h.tree();
    tree.settle_row_keys(|list, child| {
        let is_elsewhere = tree.root_of(list).and_then(crate::drawers::drawing).is_some();
        #[cfg(feature = "overlay-surfaces")]
        let is_elsewhere = is_elsewhere || crate::popups::holds(list);
        held.all || held.focused.contains(&child) || is_elsewhere
    });
}

/// The inspect key of row `i` of `list`: the real row's, or a row built ahead's (first_rows.rs).
pub(crate) fn inspect_key(h: &Host, list: NodeId, i: usize) -> Option<String> {
    if let Some(c) = h.tree().row(list, i) {
        return h.tree().nodes.get(&c).map(|n| n.key.clone());
    }
    let c = late_row(list, i)?;
    LATE.with(|l| l.borrow().as_ref().and_then(|l| l.host.tree().nodes.get(&c).map(|n| n.key.clone())))
}

/// Whether row `i` of `list` was last built as an empty slot.
pub(crate) fn is_empty(list: NodeId, i: usize) -> bool {
    LISTS.with(|l| l.borrow().get(&list).is_some_and(|s| s.empty.contains(&i)))
}

/// The app's JavaScript runs on this thread (node-host's `here.rs`): `rows` is answered inside
/// the call that emits it, so there is nothing to wait for.
static JS_HERE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_js_here(on: bool) {
    JS_HERE.store(on, std::sync::atomic::Ordering::Release);
}

pub fn js_here() -> bool {
    JS_HERE.load(std::sync::atomic::Ordering::Acquire)
}

fn wait_limit() -> Duration {
    if JS_HERE.load(std::sync::atomic::Ordering::Acquire) {
        return Duration::ZERO;
    }
    static MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    Duration::from_millis(*MS.get_or_init(|| std::env::var("KIT_ROWS_WAIT_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(1000)))
}

fn sync_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("KIT_ROWS_SYNC").map(|v| v != "0").unwrap_or(true))
}

/// Builds row `i` of `list`, which the real tree does not have: from a batch not yet applied, or
/// after asking the interface for it and waiting; an empty slot only when the interface is stuck.
pub fn missing(h: &Host, list: NodeId, i: usize, count: usize, est: f32, inh: &Inherited, env: Env) -> El {
    catch_up(h);
    if let Some(el) = build_late(list, i, inh, env) {
        built(list, i, false);
        return el;
    }
    if !sync_on() || BUSY.with(|b| b.borrow().get(&list).is_some_and(|&req| INBOX.0.lock().unwrap().answered < req)) {
        built(list, i, true);
        return empty_slot(est);
    }
    BUSY.with(|b| b.borrow_mut().remove(&list));
    // Ask for the rows this frame and the next ones are likely to need: a viewport and a half
    // past this row in the direction it lies from the viewport, and half a viewport behind.
    let (offset, viewport) = LISTS.with(|l| l.borrow().get(&list).map_or((0.0, 600.0), |s| (s.offset, s.viewport)));
    let vrows = (viewport / est).ceil().max(1.0) as usize;
    let below = i as f32 * est >= offset;
    let (first, last) = if below { (i.saturating_sub(vrows / 2), i + vrows * 3 / 2 + 1) } else { (i.saturating_sub(vrows * 3 / 2), i + vrows / 2 + 1) };
    let last = last.min(count);
    let req = NEXT_REQ.with(|n| {
        n.set(n.get() + 1);
        n.get()
    });
    let t0 = Instant::now();
    let asked = now_ms();
    emit(Event::Rows { id: list, first, last, req });
    let limit = wait_limit();
    let (m, c) = &INBOX;
    let mut answered = false;
    loop {
        {
            let g = m.lock().unwrap();
            let left = limit.saturating_sub(t0.elapsed());
            let upto = LATE.with(|l| l.borrow().as_ref().map_or(0, |x| x.upto));
            let news = |i: &Inbox| i.pending.back().is_some_and(|b| b.seq > upto) || i.answered >= req;
            if !news(&g) && !left.is_zero() {
                let _ = c.wait_timeout_while(g, left, |i| !news(i)).unwrap();
            }
        }
        catch_up(h);
        if late_row(list, i).is_some() || INBOX.0.lock().unwrap().answered >= req {
            answered = true;
            break;
        }
        if t0.elapsed() >= limit {
            break;
        }
    }
    let waited = t0.elapsed().as_secs_f64() * 1000.0;
    {
        let mut p = PROBE.lock().unwrap();
        if p.recording {
            p.waits.push(json!({"list": list, "row": i, "first": first, "last": last, "at": asked, "ms": waited, "answered": answered}));
        }
    }
    if let Some(el) = build_late(list, i, inh, env) {
        built(list, i, false);
        return el;
    }
    if !answered {
        // The window is drawn busy from the next frame until the app answers (busy.rs).
        eprintln!("kit: list {list}: the interface did not supply row {i} within {} ms", limit.as_millis());
        BUSY.with(|b| b.borrow_mut().insert(list, req));
        crate::busy::rows_unanswered(asked);
    }
    built(list, i, true);
    empty_slot(est)
}

/// A slot left empty (the old behaviour, or after the watchdog): it does not move, and like
/// every element it neither fades in nor out (presence is opt-in, lib.rs).
fn empty_slot(est: f32) -> El {
    el().h(est).w_full().motion(rune::Spring::NONE)
}

fn build_late(list: NodeId, i: usize, inh: &Inherited, env: Env) -> Option<El> {
    LATE.with(|l| {
        let l = l.borrow();
        let late = l.as_ref()?;
        let c = *late.rows.get(&(list, i))?;
        row_root();
        Some(build(&late.host, c, inh, env, None))
    })
}

// ---------------------------------------------------------------------------------------------
// The probe

#[derive(Default)]
struct ListState {
    /// The list's id in the inspect tree.
    key: String,
    offset: f32,
    viewport: f32,
    /// The furthest the list scrolls (a template list's; 0 for others).
    max: f32,
    est: f32,
    /// How many rows stand side by side in a line, for a list with an item's width.
    columns: Option<usize>,
    count: usize,
    /// Rows last built as empty slots.
    empty: BTreeSet<usize>,
    /// How many times the renderer has asked for a row's key.
    keys: u64,
}

/// Row `i` of `list` was built, empty or with content.
pub fn built(list: NodeId, i: usize, empty: bool) {
    LISTS.with(|l| {
        let mut l = l.borrow_mut();
        let s = l.entry(list).or_default();
        if empty {
            s.empty.insert(i);
        } else {
            s.empty.remove(&i);
        }
    });
}

/// The list scrolled or was laid out (called before the frame draws).
pub fn scrolled(list: NodeId, key: &str, offset: f32, viewport: f32, est: f32, columns: Option<usize>, count: usize) {
    LISTS.with(|l| {
        let mut l = l.borrow_mut();
        let s = l.entry(list).or_default();
        if s.key != key {
            s.key = key.to_string();
        }
        s.offset = offset;
        s.viewport = viewport;
        s.est = est;
        s.columns = columns;
        s.count = count;
        s.empty.retain(|&i| i < count);
    });
}

/// How many of `list`'s rows fill its view.
pub(crate) fn in_a_view(list: NodeId) -> usize {
    LISTS.with(|l| {
        l.borrow().get(&list).filter(|s| s.est > 0.0).map_or(0, |s| {
            let (first, last) = visible_rows(0.0, s.viewport, s.est);
            (last - first) * s.columns.unwrap_or(1)
        })
    })
}

/// How far template list `list` scrolls, as laid out for the next frame (with [`scrolled`]).
pub fn scroll_max(list: NodeId, max: f32) {
    LISTS.with(|l| l.borrow_mut().entry(list).or_default().max = max);
}

/// The visible range and its empty slots, per list, as drawn now.
#[allow(clippy::type_complexity)]
fn current() -> Vec<(NodeId, String, usize, usize, Vec<usize>, f32, f32, f32, u64)> {
    LISTS.with(|l| {
        l.borrow()
            .iter()
            .filter(|(_, s)| s.est > 0.0)
            .map(|(id, s)| {
                let (first, last) = visible_rows(s.offset, s.viewport, s.est);
                let columns = s.columns.unwrap_or(1);
                let (first, last) = (first * columns, (last * columns).min(s.count));
                (*id, s.key.clone(), first, last, s.empty.range(first..last.max(first)).copied().collect(), s.offset, s.viewport, s.max, s.keys)
            })
            .collect()
    })
}

#[derive(Default)]
struct Probe {
    recording: bool,
    started: f64,
    frames: Vec<Value>,
    waits: Vec<Value>,
    ranges: Vec<Value>,
    traces: Vec<Value>,
    /// Each drawn frame's paint of the nodes named in `KIT_WATCH_DRAWN`, and the pointer's
    /// buttons as the window took them.
    drawn: Vec<Value>,
    buttons: Vec<Value>,
    submitted: HashMap<u64, f64>,
    applied: HashMap<u64, f64>,
    /// The latest state, for a request without `record`.
    last: Vec<Value>,
    /// The last batch applied, and the watched nodes' props as it left them
    /// (`KIT_WATCH_NODES`): what the next frame draws.
    last_seq: u64,
    watched: Value,
    /// Fields edited since recording began: node id -> the text the edit left, and when.
    edited: serde_json::Map<String, Value>,
    /// The frames drawn so far that show a watched element leaving (`stand_still`).
    #[cfg(feature = "test-hooks")]
    leaving_frames: u32,
    /// For each root of the tree, what its view ran since its last recorded frame, so each frame
    /// says what its own update spent building the view and how many elements it built (the rest
    /// of `update` is the renderer's: events, layout, text and paint).
    views: HashMap<Slot, Views>,
}

/// How often a view ran, how long that took and how many elements it built.
#[derive(Default)]
struct Views {
    runs: u64,
    us: f64,
    built: u64,
}

/// The view of `root` ran.
pub fn note_view(slot: Slot, us: f64, built: u64) {
    let mut p = PROBE.lock().unwrap();
    if p.recording {
        let v = p.views.entry(slot).or_default();
        v.runs += 1;
        v.us += us;
        v.built += built;
    }
}

/// Nodes whose props each recorded frame lists (`KIT_WATCH_NODES`, keys separated by commas):
/// for checks that read what each drawn frame showed, such as one update in one pass
/// (tests/conformance, `one-pass`).
static WATCH: std::sync::LazyLock<Vec<String>> = std::sync::LazyLock::new(|| {
    std::env::var("KIT_WATCH_NODES").map(|v| v.split(',').filter(|s| !s.is_empty()).map(String::from).collect()).unwrap_or_default()
});

/// An event to the app: while recording, a field's text as the user's edit left it (`Input`),
/// which the field draws from the next frame on, before the app has answered.
pub fn note_event(e: &Event) {
    if let Event::Input { id, v, .. } = e {
        let mut p = PROBE.lock().unwrap();
        if p.recording {
            p.edited.insert(id.to_string(), json!({"v": v, "at": now_ms()}));
        }
    }
}

/// A batch was applied, on the drawing thread: while recording, the watched nodes' props as the
/// tree holds them now, which is what the next frame draws (a batch is applied whole, between
/// frames).
pub fn watch(h: &Host, seq: u64) {
    let mut p = PROBE.lock().unwrap();
    if !p.recording {
        return;
    }
    p.last_seq = seq;
    if WATCH.is_empty() {
        return;
    }
    let mut m = serde_json::Map::new();
    for n in h.tree().nodes.values() {
        if WATCH.contains(&n.key) {
            let mut raw = n.raw.clone();
            raw.remove("children");
            raw.extend(n.sent_classes().map(|tw| ("tw".to_string(), tw.clone())));
            m.insert(n.key.clone(), Value::Object(raw));
        }
    }
    p.watched = Value::Object(m);
}

static PROBE: std::sync::LazyLock<Mutex<Probe>> = std::sync::LazyLock::new(Default::default);

/// The core sent a `range` event.
/// A virtual list `list` of `count` rows was laid out at `offset` in a viewport of `viewport`
/// (its scroll's hook, called at every layout): tells the app the rows it shows (`range`), only
/// when they differ from what it last told it for this list, across builds of the element. Before
/// T471 the last range sent was kept in the element, which is made anew at every build, so each
/// run of the view (every commit, every key) sent the app the same range again. With `columns` rows
/// to a line, `est` is a line's height, and another number of them is told too.
pub fn report_range(list: NodeId, offset: f32, viewport: f32, est: f32, columns: Option<usize>, count: usize) {
    let in_line = columns.unwrap_or(1);
    let (first, last) = visible_range(offset, viewport, est, count.div_ceil(in_line));
    let (first, last) = (first * in_line, (last * in_line).min(count));
    if crate::live::shared().ranges.insert(list, (first, last, columns)) == Some((first, last, columns)) {
        return;
    }
    range_sent(list, first, last);
    emit(Event::Range { id: list, first, last, columns });
}

fn range_sent(list: NodeId, first: usize, last: usize) {
    let mut p = PROBE.lock().unwrap();
    if p.recording {
        p.ranges.push(json!({"list": list, "first": first, "last": last, "at": now_ms()}));
    }
}

/// A batch reached the backend (the interface's thread).
pub fn note_submit(b: &Batch) {
    let mut p = PROBE.lock().unwrap();
    if p.recording {
        let t = now_ms();
        p.submitted.insert(b.seq, t);
        if let Some(tr) = &b.trace {
            p.traces.push(json!({"seq": b.seq, "trace": tr, "ops": b.ops.len(), "submitted": t}));
        }
    }
}

fn lists_json() -> Vec<Value> {
    current()
        .into_iter()
        .map(|(id, key, first, last, empty, offset, viewport, max, keys)| {
            json!({"list": id, "id": key, "first": first, "last": last, "offset": offset, "viewport": viewport, "max": max, "empty": empty, "keys": keys})
        })
        .collect()
}

/// Called after each frame the window `slot` drew, once it is encoded: what the lists hold now is what
/// that frame shows. Records the frame while recording: when it started, how long the update
/// (input, the view, layout with any wait for rows, paint) and the encoding took, and the empty
/// slots of each list's visible rows. The renderer's hook changes nothing about when frames run.
pub fn frame_encoded(slot: Slot, f: &rune::FrameEncoded) {
    if f.outcome() != rune::FrameOutcome::Drawn || !PROBE.lock().unwrap().recording {
        return;
    }
    let wall = |at: Instant| now_ms() - Instant::now().saturating_duration_since(at).as_secs_f64() * 1000.0;
    let lists = lists_json();
    // The surfaces' frames come to the app's own state, each with its overlay's name.
    let slot = f.window().and_then(crate::shell::slot_of).unwrap_or(slot);
    let mut p = PROBE.lock().unwrap();
    if p.recording {
        let v = p.views.remove(&slot).unwrap_or_default();
        let mut fr = json!({"window": f.window(), "at": wall(f.at()), "started": f.started().map(wall), "update": f.update_ms(), "encode": f.encode_ms(), "lists": lists.clone(), "seq": p.last_seq,
            "view": v.us / 1000.0, "views": v.runs, "built": v.built,
            "assistive": crate::ASSISTIVE.load(std::sync::atomic::Ordering::Relaxed)});
        if !WATCH.is_empty() {
            fr["watched"] = p.watched.clone();
            fr["edited"] = Value::Object(p.edited.clone());
        }
        p.frames.push(fr);
    }
    p.last = lists;
}

/// Nodes (testIDs) whose paint each drawn frame records while recording (`KIT_WATCH_DRAWN`,
/// separated by commas): for checks of motion frame by frame, such as a fade interrupted by a
/// second click (packages/components/test/behaviour.py, `switch.interrupted`).
static WATCH_DRAWN: std::sync::LazyLock<Vec<String>> = std::sync::LazyLock::new(|| {
    std::env::var("KIT_WATCH_DRAWN").map(|v| v.split(',').filter(|s| !s.is_empty()).map(String::from).collect()).unwrap_or_default()
});

/// Whether node `id` is watched: named, or matched by a name ending in `*` (a prefix, such as
/// `files-table-*` for every row of a table).
fn watched(id: &str) -> bool {
    WATCH_DRAWN.iter().any(|w| w.strip_suffix('*').map_or(w == id, |p| id.starts_with(p)))
}

/// Whether any node's paint is recorded per frame (`KIT_WATCH_DRAWN`).
pub fn watches_drawn() -> bool {
    !WATCH_DRAWN.is_empty()
}

/// After each drawn frame, while recording: the watched nodes as drawn, their fill as the
/// renderer resolved it (`fill`: the element's own, as it animates; `shown`: with a pressed,
/// hovered or focused replacement applied, what the frame paints) and their bounds.
pub fn frame_drawn(rt: &rune::Runtime<Host>) {
    if WATCH_DRAWN.is_empty() || !PROBE.lock().unwrap().recording {
        return;
    }
    let mut m = serde_json::Map::new();
    // The element whose focus the frame shows as keyboard focus (its ring, if it draws one), by
    // test id or role and name: a frame after a pointer press should have none (the owner's
    // rule of 2026-12-16), except in a text field, which shows its focus however it came.
    let mut visible = Vec::new();
    for e in rt.elements() {
        if e.focus_visible {
            visible.push(json!({"id": e.test_id, "role": e.role, "label": e.accessible_name.clone().or(e.label.clone())}));
        }
        let Some(id) = e.test_id.as_ref().filter(|t| watched(t)) else { continue };
        // How it is drawn beyond its place: faded, scaled or leaving (a row fading in or out of
        // a list), and its name, so a check can tell a row drawn with another row's content.
        m.insert(
            id.clone(),
            json!({
                "fill": e.fill.hex(), "shown": e.effective_fill.map(|c| c.hex()), "rect": e.rect,
                "opacity": e.opacity * e.layer_opacity, "scale": e.scale, "exiting": e.exiting,
                // The blur it is drawn with, in points: its own and its ancestors' summed (a
                // blur fade's radius as it is drawn this frame; 0 at rest).
                "blur": e.blur,
                // How far its scroll views carry it: `rect` plus this is its place in the content.
                "scrolled": e.scrolled,
                // The part of `rect` its ancestors' clips leave visible (a multi-line field's
                // box), and on the focused field its caret's line, both in window points.
                "visible": e.visible,
                "caret": e.caret,
                "label": e.accessible_name.clone().or(e.label.clone()).or(e.text.clone()),
            }),
        );
    }
    let mut p = PROBE.lock().unwrap();
    if p.recording {
        #[cfg(feature = "test-hooks")]
        if m.values().any(|n| n["exiting"] == true) {
            p.leaving_frames += 1;
            stand_still(p.leaving_frames);
        }
        p.drawn.push(json!({"at": now_ms(), "nodes": m, "focusVisible": visible}));
    }
}

/// In the behaviour checks' build only: with KIT_TEST_STAND_STILL=N,MS the drawing thread is held for
/// MS milliseconds, once a recording, after the N-th frame that shows a watched element leaving, as
/// on a machine too busy to draw (T442).
#[cfg(feature = "test-hooks")]
fn stand_still(leaving_frames: u32) {
    static ASKED: std::sync::LazyLock<Option<(u32, u64)>> = std::sync::LazyLock::new(|| {
        let v = std::env::var("KIT_TEST_STAND_STILL").ok()?;
        let (after, ms) = v.split_once(',')?;
        Some((after.parse().ok()?, ms.parse().ok()?))
    });
    if let Some((_, ms)) = ASKED.filter(|(after, _)| *after == leaving_frames)
        && let Some(h) = crate::HANDLE.get()
    {
        h.update_if(move |_, _| {
            std::thread::sleep(Duration::from_millis(ms));
            false
        });
    }
}

/// A pointer button went down or up in the window, while recording.
pub fn note_button(ev: &rune::WindowEvent) {
    if let rune::WindowEvent::PointerButton { pressed, .. } = ev {
        let mut p = PROBE.lock().unwrap();
        if p.recording {
            p.buttons.push(json!({"at": now_ms(), "down": pressed}));
        }
    }
}

/// The inspect request `lists`.
pub fn report(record: Option<bool>) -> Value {
    match record {
        Some(true) => {
            *PROBE.lock().unwrap() = Probe { recording: true, started: now_ms(), ..Probe::default() };
            json!(true)
        }
        Some(false) => {
            let mut p = PROBE.lock().unwrap();
            let p = std::mem::take(&mut *p);
            let mut seqs: Vec<_> = p.submitted.keys().copied().collect();
            seqs.sort();
            let batches: Vec<Value> = seqs.iter().map(|s| json!({"seq": s, "submitted": p.submitted[s], "applied": p.applied.get(s)})).collect();
            json!({"started": p.started, "stopped": now_ms(), "frames": p.frames, "waits": p.waits, "ranges": p.ranges,
                   "traces": p.traces, "batches": batches, "drawn": p.drawn, "buttons": p.buttons})
        }
        None => {
            // The state as drawn now, read on the drawing thread, which owns it.
            let (send, recv) = std::sync::mpsc::channel();
            if let Some(h) = crate::HANDLE.get() {
                h.update_if(move |_h: &mut Host, _tx: &mut Tx| {
                    let _ = send.send(lists_json());
                    false
                });
            }
            json!({"lists": recv.recv_timeout(Duration::from_secs(5)).unwrap_or_else(|_| PROBE.lock().unwrap().last.clone())})
        }
    }
}

thread_local! {
    static ROW_ROOT: Cell<bool> = const { Cell::new(false) };
}

/// The next element built is the root of a list's row: it appears and leaves without motion.
pub fn row_root() {
    ROW_ROOT.with(|r| r.set(true));
}

/// Whether the element being built is a row's root (and clears it).
pub fn take_row_root() -> bool {
    ROW_ROOT.with(|r| r.replace(false))
}

/// A list keeps its visible rows in place when rows are inserted or removed above them, but only
/// once it is scrolled away from its top: at the top, a row inserted first shows, as in a Mac
/// table. The renderer's virtual list anchors on its own, so it is turned off while the list's
/// last known offset is its top.
pub fn anchoring(list_el: El, list: NodeId) -> El {
    let at_top = crate::live::shared().scrolls.get(&list).is_none_or(|o| o[1] <= 0.5);
    if at_top { list_el.no_scroll_anchor() } else { list_el }
}
