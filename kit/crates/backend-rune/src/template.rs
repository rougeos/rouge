//! Template lists (`docs/lists.md`): rows built on this thread, while drawing, from the list's
//! template and records in the core. No row waits for the interface.
//!
//! A row is instantiated as ordinary nodes in a scratch tree of the list's own, with node ids
//! from a range the interface never uses, and drawn by the same code as every other node, so a
//! template row looks and behaves exactly as the same elements sent one by one. A row keeps its
//! nodes, by record key, while its record is unchanged. A press on a node that has a handler
//! becomes a `row` event with the record's key ([`translate`]).

use std::borrow::Cow;
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use kit_core::NodeId;
use kit_core::protocol::{Event, PressMods};
use kit_core::style::{Env, Inherited};
use kit_core::record::Record;
use kit_core::template::{ListData, TNode};
use kit_core::tree::Node;
use rune::{El, ScrollSpec, col, el};
use serde_json::Map;

use crate::live::shared;
use crate::view::{Host, build};
use crate::now_ms;

/// Node ids of template rows start here; the interface allocates upward from 1.
const BASE: NodeId = 0xC000_0000;
static NEXT: AtomicU32 = AtomicU32::new(BASE);

/// Whether `id` is a template row's node.
pub fn is_row(id: NodeId) -> bool {
    id >= BASE
}

/// What a template row's node reports: its list, its record's key, and the action numbers of a
/// press, of a held press, of a secondary press and of its named actions.
struct Actions {
    list: NodeId,
    key: String,
    press: Option<u32>,
    long_press: Option<u32>,
    context: Option<u32>,
    named: Vec<u32>,
}

static ACTIONS: Mutex<Option<HashMap<NodeId, Actions>>> = Mutex::new(None);

#[derive(Default)]
struct Scratch {
    host: Host,
    /// (record key, node's place in the template) -> node id.
    ids: HashMap<(String, usize), NodeId>,
    /// Record key -> (the row's root node, the record version it was built at, when last used).
    rows: HashMap<String, (NodeId, u64, u64)>,
    uses: u64,
}

/// Rows kept instantiated per list; past it the least recently drawn are dropped.
const KEEP_ROWS: usize = 1200;

impl Scratch {
    fn evict(&mut self, places: usize) {
        if self.rows.len() <= KEEP_ROWS {
            return;
        }
        let mut by_use: Vec<(u64, String)> = self.rows.iter().map(|(k, v)| (v.2, k.clone())).collect();
        by_use.sort();
        let mut actions = ACTIONS.lock().unwrap();
        for (_, k) in by_use.into_iter().take(KEEP_ROWS / 3) {
            self.rows.remove(&k);
            for p in 0..places {
                if let Some(id) = self.ids.remove(&(k.clone(), p)) {
                    self.host.tree_mut().nodes.remove(&id);
                    if let Some(a) = actions.as_mut() {
                        a.remove(&id);
                    }
                }
            }
        }
    }
}

thread_local! {
    static SCRATCH: RefCell<HashMap<NodeId, Scratch>> = RefCell::new(HashMap::new());
}

/// Deleted lists take their scratch trees and row actions with them (host.rs).
pub(crate) fn forget_deleted(gone: &[NodeId]) {
    SCRATCH.with(|s| {
        let mut s = s.borrow_mut();
        for list in gone {
            let Some(sc) = s.remove(list) else { continue };
            if let Some(a) = ACTIONS.lock().unwrap().as_mut() {
                for id in sc.ids.values() {
                    a.remove(id);
                }
            }
        }
    });
}

/// The template lists' tables, for the inspect interface's `memory` (T541): the scratch trees
/// kept (one a list), their nodes and rows, and the row actions.
pub(crate) fn counts() -> serde_json::Value {
    let actions = ACTIONS.lock().unwrap().as_ref().map_or(0, |a| a.len());
    SCRATCH.with(|s| {
        let s = s.borrow();
        serde_json::json!({
            "scratches": s.len(),
            "scratch_nodes": s.values().map(|sc| sc.host.tree().nodes.len()).sum::<usize>(),
            "scratch_rows": s.values().map(|sc| sc.rows.len()).sum::<usize>(),
            "scratch_ids": s.values().map(|sc| sc.ids.len()).sum::<usize>(),
            "actions": actions,
        })
    })
}

/// A press, a held press, a secondary press or a named action the backend emits for a node of a
/// template row becomes the row's event.
pub fn translate(e: Event) -> Event {
    let (id, mods, at) = match e {
        Event::Press { id, mods } | Event::LongPress { id, mods } if id >= BASE => (id, mods, None),
        Event::Context { id, x, y } if id >= BASE => (id, PressMods::default(), Some([x, y])),
        Event::Action { id, early, .. } if id >= BASE => (id, PressMods { early, ..Default::default() }, None),
        e => return e,
    };
    let actions = ACTIONS.lock().unwrap();
    let found = actions.as_ref().and_then(|m| m.get(&id));
    let action = found.and_then(|a| match e {
        Event::LongPress { .. } => a.long_press,
        Event::Context { .. } => a.context,
        Event::Action { n, .. } => a.named.get(n).copied(),
        _ => a.press,
    });
    match (found, action) {
        (Some(a), Some(action)) => Event::Row { id: a.list, key: a.key.clone(), action, mods, at },
        _ => e,
    }
}

/// The renderer's key of the virtual slot of template list `id` that holds the record keyed `k`.
pub fn row_key(id: NodeId, k: &str) -> String {
    format!("t{id}-{k}")
}

/// The scroll view and virtual rows of template list `id`.
pub fn list(h: &Host, id: NodeId, ver: u64, key: &str, inh: &Inherited, env: Env) -> El {
    let tree = h.tree();
    let Some(data) = tree.lists.get(&id) else { return el() };
    // The rows are in a tree of their own, where they do not see the list box they are in.
    if cfg!(target_os = "macos") {
        SCRATCH.with(|s| s.borrow_mut().entry(id).or_default().host.tree_mut().rows_of = tree.mac_list_around(id));
    }
    let count = data.records.len();
    let est = row_height(&tree, id);
    let inh = inh.clone();
    let list_key = key.to_string();
    // A list whose rows are put in order by dragging (reorder.rs), and the drag it shows.
    let is_reorderable = data.reorder_fields.is_some();
    let held = if is_reorderable { crate::reorder::drawn(h, id).map(|d| d.block) } else { None };
    let drag_revision = if is_reorderable { crate::reorder::revision() } else { 0 };
    // Rows are built as they scroll into view, outside this build: they keep its groups.
    let groups = crate::group_focus::context();
    // A list that follows its end lands added rows at their full height at once (D70): the
    // growth spring would ease them in, and the end would be followed over several frames.
    let follow = tree.nodes.get(&id).is_some_and(|n| n.props.follow_end);
    let growth = if follow { rune::GrowthSpec { spring: rune::Spring::NONE, ..Default::default() } } else { rune::GrowthSpec::default() };
    let rows = col()
        .w_full()
        .growth(growth)
        // The rows' container lands at once in every commit (D62): without it the renderer's
        // default spring moves the rows when a change of data animates.
        .motion(rune::Spring::NONE)
        .virtual_rows(
            count,
            est,
            move |h: &Host, i| -> Cow<'_, str> {
                crate::rows::asked_key(id);
                Cow::Owned(slot_key(h, id, i))
            },
            move |h: &Host, i| {
                crate::rows::built(id, i, false);
                let given = h.tree().row(id, i);
                match given {
                    // A row the interface renders itself (the escape hatch) takes the slot.
                    Some(c) => {
                        crate::rows::row_root();
                        build(h, c, &inh, env, None)
                    }
                    None => {
                        let build_row = || crate::group_focus::within(&groups, || row(h, id, i, &inh, env)).unwrap_or_else(|| el().h(est).w_full().motion(rune::Spring::NONE));
                        let Some(block) = held.as_deref() else { return build_row() };
                        let part = crate::reorder::part(h, id, i, block);
                        if matches!(part, Some(crate::reorder::Part::Under)) {
                            return el().h(0.0).w_full().motion(rune::Spring::NONE);
                        }
                        // What is dragged leaves its place to the room made where it would go.
                        if part.is_some() {
                            return build_row().opacity(0.0);
                        }
                        let row = build_row();
                        let key = h.tree().lists.get(&id).map(|d| d.key(i)).unwrap_or_default();
                        match crate::reorder::aside(h, id, est, i, &key) {
                            Some(aside) if crate::paint::is_motion_reduced() => row.live_offset(&aside),
                            Some(aside) => row.live_offset(aside.smooth(crate::paint::spring(kit_core::theme::LAYOUT_SPRING))),
                            None => row,
                        }
                    }
                }
            },
        )
        .virtual_rows_version(ver ^ (drag_revision << 40));
    // A row's place among those a reader counts. The renderer asks for it only while one reads, and the
    // rows that do not count are looked for when it first does.
    let rows = if data.counted_field.is_some() {
        let (program, others) = (h.program.clone(), OnceCell::new());
        rows.virtual_row_set_pos(move |i| {
            let others = others.get_or_init(|| program.tree().lists.get(&id).and_then(ListData::uncounted).unwrap_or_default());
            others.binary_search(&i).err().map(|before| (i - before + 1, Some(count.saturating_sub(others.len()))))
        })
    } else {
        rows
    };
    let rows = crate::rows::anchoring(rows, id);
    // Answers the `scroll` request with the top before the first scroll.
    shared().scrolls.entry(id).or_insert([0.0, 0.0]);
    let view = col().scroll(ScrollSpec::default()).min_h(0.0).on_scroll_offset(move |pos| {
        shared().scrolls.insert(id, pos.offset);
        // Whether the list is at its end, for one that follows it (`follow_end`).
        shared().at_end.insert(id, pos.offset[1] >= pos.max[1] - 1.0);
        crate::rows::scrolled(id, &list_key, pos.offset[1], pos.viewport[1], est, count);
        crate::rows::scroll_max(id, pos.max[1]);
        crate::rows::report_range(id, pos.offset[1], pos.viewport[1], est, count);
    });
    // A following list at its end stays there when its own height changes (the compose field
    // below it grows or shrinks, the window is resized) or its rows' do, in the frame laid out
    // with the change, with no glide (D70). Scrolled up, it keeps its place.
    let view = if follow { view.keep_end_in_view() } else { view };
    if !is_reorderable {
        return view.child(rows);
    }
    view.scroll_drag_auto_scroll(crate::reorder::edge_scroll()).child(rows.drawn_rect_into(&crate::reorder::content_rect(id)))
}

fn row_height(tree: &kit_core::tree::Tree, id: NodeId) -> f32 {
    tree.nodes.get(&id).and_then(|n| n.props.estimate).unwrap_or(kit_core::theme::VLIST_DEFAULT_ESTIMATE)
}

/// The drag of a list's rows, put on the box around its scroll view (`e`; `is_boxed` once the scroll
/// bar has made one). Outside the scroll view, a finger's pan stays a pan: the renderer lets a scroll
/// view inside what claims a drag win. The dragged row's copy is drawn here too, over the list and
/// so over its fade.
pub(crate) fn draggable_rows(h: &Host, e: El, is_boxed: bool, id: NodeId, inh: &Inherited, env: Env) -> El {
    let tree = h.tree();
    if tree.lists.get(&id).is_none_or(|d| d.reorder_fields.is_none()) {
        return e;
    }
    let est = row_height(&tree, id);
    let lift = slotted(&tree, id, "reorder-lift");
    drop(tree);
    let around = if is_boxed {
        e
    } else {
        let (_, _, outer, viewport) = e.wrap_scroll_area((file!(), line!(), column!()));
        outer.child(viewport)
    };
    let takes = move |e: El, is_horizontal: bool| {
        e.on_drag(move |h: &mut Host, d: &mut rune::Drag, tx: &mut rune::Tx| crate::reorder::input(h, id, est, d, tx))
            .drag_threshold(crate::reorder::THRESHOLD)
            .claims_drag_axis(is_horizontal)
    };
    // The renderer's claim is of one axis, and a press that first travels along the other is given up
    // for good: a second box around the first takes those that set off sideways.
    let (_, _, outer, inner) = takes(around, false).wrap_scroll_area((file!(), line!(), column!()));
    let around = takes(outer.child(inner), true);
    let Some(d) = crate::reorder::drawn(h, id) else { return around };
    let Some(copy) = copy_of(h, id, &d.block, inh, env) else { return around };
    let lift = lift.map(|c| build(h, c, inh, env, None));
    around.child(col().absolute(0.0, 0.0).w_full().h(est).inert().live_offset(&d.copy).children(lift).child(col().absolute(0.0, 0.0).w_full().h(est).child(copy)))
}

/// The child of list `id` drawn as its part `name`.
fn slotted(tree: &kit_core::tree::Tree, id: NodeId, name: &str) -> Option<NodeId> {
    tree.nodes.get(&id)?.children.iter().copied().find(|c| tree.nodes.get(c).is_some_and(|c| c.props.slot.as_deref() == Some(name)))
}

/// The dragged row drawn once more, from nodes of its own that no action or test name leads to.
fn copy_of(h: &Host, list: NodeId, key: &str, inh: &Inherited, env: Env) -> Option<El> {
    let tree = h.tree();
    let data = tree.lists.get(&list)?;
    let t = data.template.as_ref()?;
    let rec = (0..data.records.len()).find(|&i| data.key(i) == key).and_then(|i| data.records.get(i))?;
    let mut sc = Scratch::default();
    let root = instantiate(&mut sc, data, list, key, t, rec, 0, now_ms(), &mut 0)?;
    // Its own ids, and no press reaches it (`inert`): what it registered is taken away again.
    if let Some(a) = ACTIONS.lock().unwrap().as_mut() {
        for id in sc.ids.values() {
            a.remove(id);
        }
    }
    for n in sc.host.tree_mut().nodes.values_mut() {
        n.props.id = None;
        n.key = format!("drag-{}", n.key);
    }
    Some(build(&sc.host, root, inh, env, None))
}

/// The key of row `i`'s element in list `list`.
pub(crate) fn slot_key(h: &Host, list: NodeId, i: usize) -> String {
    let tree = h.tree();
    match tree.row(list, i) {
        Some(c) => format!("r{c}"),
        None => format!("t{list}-{}", tree.lists.get(&list).map(|d| d.key(i)).unwrap_or_default()),
    }
}

/// The slot's key of the record keyed `k`, for a place to show: a row the interface draws itself
/// has its element's key, not the record's (`slot_key`).
pub(crate) fn record_key(h: &Host, list: NodeId, k: &str) -> String {
    let tree = h.tree();
    let drawn = tree.lists.get(&list).zip(tree.nodes.get(&list)).and_then(|(data, n)| {
        n.children.iter().find(|c| tree.nodes.get(c).and_then(|c| c.props.index).is_some_and(|i| data.key(i) == k))
    });
    drawn.map_or_else(|| row_key(list, k), |c| format!("r{c}"))
}

/// Builds row `i` of template list `list` from its record.
fn row(h: &Host, list: NodeId, i: usize, inh: &Inherited, env: Env) -> Option<El> {
    let tree = h.tree();
    let data = tree.lists.get(&list)?;
    let t = data.template.as_ref()?;
    let rec = data.records.get(i)?;
    let key = data.key(i);
    let ver = data.changed.get(i).copied().unwrap_or(0);
    SCRATCH.with(|s| {
        let mut s = s.borrow_mut();
        let sc = s.entry(list).or_default();
        sc.uses += 1;
        let uses = sc.uses;
        let root = match sc.rows.get_mut(&key) {
            Some((root, v, used)) if *v == ver => {
                *used = uses;
                *root
            }
            _ => {
                sc.evict(t.size());
                let mut place = 0;
                let now = now_ms();
                let root = instantiate(sc, data, list, &key, t, rec, ver, now, &mut place)?;
                sc.rows.insert(key.clone(), (root, ver, uses));
                root
            }
        };
        // The slot's own element takes the row's key in the list; the row's root keeps its id
        // (for tests, agents and accessibility) inside it.
        crate::rows::row_root();
        let row = build(&sc.host, root, inh, env, None);
        // The slot itself does not move (and, as every element, does not fade: lib.rs).
        Some(col().w_full().motion(rune::Spring::NONE).child(row))
    })
}

/// Puts the nodes of `t` for one record into the scratch tree; returns the root's id, or `None`
/// when the template hides it for this record.
#[allow(clippy::too_many_arguments)]
fn instantiate(sc: &mut Scratch, data: &ListData, list: NodeId, key: &str, t: &TNode, rec: &Record, ver: u64, now: f64, place: &mut usize) -> Option<NodeId> {
    let here = *place;
    *place += 1;
    let props = data.props_for(t, rec, now);
    let Some(props) = props else {
        *place += t.size() - 1;
        return None;
    };
    let id = *sc.ids.entry((key.to_string(), here)).or_insert_with(|| NEXT.fetch_add(1, Ordering::Relaxed));
    if t.on_press.is_some() || t.on_long_press.is_some() || t.on_context.is_some() || !t.on_actions.is_empty() {
        let actions = Actions { list, key: key.to_string(), press: t.on_press, long_press: t.on_long_press, context: t.on_context, named: t.on_actions.clone() };
        ACTIONS.lock().unwrap().get_or_insert_with(HashMap::new).insert(id, actions);
    }
    let mut children = Vec::with_capacity(t.children.len());
    for c in &t.children {
        if let Some(cid) = instantiate(sc, data, list, key, c, rec, ver, now, place) {
            children.push(cid);
        }
    }
    let mut tree = sc.host.tree_mut();
    for c in &children {
        if let Some(n) = tree.nodes.get_mut(c) {
            n.parent = id;
        }
    }
    let node_key = props.id.clone().unwrap_or_else(|| format!("n{id}"));
    let node = Node { kind: t.kind, raw: Map::new(), classes: None, props, parent: kit_core::ROOT, children, ver, inputs_below: 0, key: node_key };
    tree.nodes.insert(id, Box::new(node));
    Some(id)
}
