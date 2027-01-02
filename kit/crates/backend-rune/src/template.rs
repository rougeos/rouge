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
use kit_core::props::Offer;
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

/// Rows kept instantiated per list; past it a third of them go, the least recently drawn first.
const KEEP_ROWS: usize = 1200;
/// A list whose items lie side by side can show more than that at once. It keeps this many views of
/// them: what is left after a third has gone is still more than the renderer builds around a view.
///
/// Measured in the largest case, an icon grid of 10,000 files at 48 pt in a window of 3,800 by 2,100
/// points, about 630 items in view: the app has 91 MB in use as the grid opens, and 158 MB after eight
/// views of scrolling, 18 MB more than when a row held a whole line of them (T2395).
const KEEP_VIEWS: usize = 6;

impl Scratch {
    fn evict(&mut self, places: usize, in_a_view: usize) {
        let keep = KEEP_ROWS.max(KEEP_VIEWS * in_a_view);
        if self.rows.len() <= keep {
            return;
        }
        let mut by_use: Vec<(u64, String)> = self.rows.iter().map(|(k, v)| (v.2, k.clone())).collect();
        by_use.sort();
        let mut actions = ACTIONS.lock().unwrap();
        for (_, k) in by_use.into_iter().take(keep / 3) {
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

/// What a drag takes that begins on the selected row `id`: the offers of every selected row of its
/// list, in the order the records stand, which is the order on the screen. It is read from the
/// records as the drag starts, so rows that are not built are in it, and no record holds another's
/// offer (docs/drags.md, "Out of the window").
pub(crate) fn selected_offer(h: &Host, id: NodeId) -> Option<Offer> {
    let list = ACTIONS.lock().unwrap().as_ref()?.get(&id)?.list;
    let tree = h.tree();
    let data = tree.lists.get(&list)?;
    let t = data.template.as_ref().and_then(offering)?;
    let now = now_ms();
    let mut all = Offer::default();
    let mut texts = Vec::new();
    for rec in &data.records {
        let Some(p) = data.props_for(t, rec, now).filter(|p| p.selected && !p.disabled) else { continue };
        if let Some(offer) = p.rare.as_ref().and_then(|r| r.offer.as_ref()) {
            all.files.extend_from_slice(&offer.files);
            texts.extend(offer.text.clone());
        }
    }
    all.text = (!texts.is_empty()).then(|| texts.join("\n"));
    Some(all)
}

/// Whether the row that the element `id` is of is selected, as the template's node that offers (the
/// row itself) says.
pub(crate) fn is_selected_row(h: &Host, id: NodeId) -> bool {
    let Some((list, key)) = row_of(id) else { return false };
    let tree = h.tree();
    let Some(data) = tree.lists.get(&list) else { return false };
    let Some(t) = data.template.as_ref().and_then(offering) else { return false };
    let Some(i) = (0..data.records.len()).find(|&i| data.key(i) == key) else { return false };
    data.props_for(t, &data.records[i], now_ms()).is_some_and(|p| p.selected && !p.disabled)
}

/// The list and the key of the row that the element `id` is of; `None` for a node of the tree.
pub(crate) fn row_of(id: NodeId) -> Option<(NodeId, String)> {
    ACTIONS.lock().unwrap().as_ref()?.get(&id).map(|a| (a.list, a.key.clone()))
}

/// The template's node that offers something to a drag.
fn offering(t: &TNode) -> Option<&TNode> {
    if t.bind_offer.is_some() || t.props.rare.as_ref().is_some_and(|r| r.offer.is_some()) {
        return Some(t);
    }
    t.children.iter().find_map(offering)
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

/// Each row's key in template list `id`, as the renderer asks for them.
fn slot_keys(id: NodeId) -> impl for<'a> Fn(&'a Host, usize) -> Cow<'a, str> + 'static {
    move |h, i| {
        crate::rows::asked_key(id);
        Cow::Owned(slot_key(h, id, i))
    }
}

/// The scroll view and virtual rows of template list `id`, whose own padding takes `sides` points of
/// its width.
pub fn list(h: &Host, id: NodeId, ver: u64, key: &str, sides: f32, inh: &Inherited, env: Env) -> El {
    let tree = h.tree();
    let Some(data) = tree.lists.get(&id) else { return el() };
    // The rows are in a tree of their own, where they do not see the list box they are in.
    if cfg!(target_os = "macos") {
        SCRATCH.with(|s| s.borrow_mut().entry(id).or_default().host.tree_mut().rows_of = tree.mac_list_around(id));
    }
    let count = data.records.len();
    let est = row_height(&tree, id);
    let item_width = tree.nodes.get(&id).and_then(|n| n.props.item_width);
    let inh = inh.clone();
    let list_key = key.to_string();
    // A list whose rows are put in order by dragging (reorder.rs), and the drag it shows.
    let is_reorderable = data.reorder_fields.is_some();
    let held = if is_reorderable { crate::reorder::drawn(h, id).map(|d| d.block) } else { None };
    let drag_revision = if is_reorderable { crate::reorder::revision() } else { 0 };
    // Rows are built as they scroll into view, outside this build: they keep its groups.
    let groups = crate::group_focus::context();
    // A list lands added and removed rows at their full height at once (D62, D70): the renderer's
    // growth spring would ease them in, and collapse a removed row over several frames.
    let growth = rune::GrowthSpec { spring: rune::Spring::NONE, ..Default::default() };
    // A list that follows its end keeps it in view.
    let follow = tree.nodes.get(&id).is_some_and(|n| n.props.follow_end);
    let build_row = move |h: &Host, i| {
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
    };
    // The rows' container lands at once in every commit (D62): without it the renderer's default
    // spring moves the rows when a change of data animates.
    let rows = col().w_full().motion(rune::Spring::NONE);
    let rows = match item_width {
        // As many to a line as fit, the room left over shared evenly. The renderer finds how many while
        // it lays out, so the first frame and a resized one are right as they are drawn (T2395).
        Some(width) => {
            let rows = rows.justify_around().virtual_grid(count, (width, est), slot_keys(id), build_row);
            match tree.nodes.get(&id).and_then(|n| n.props.kept_key.as_deref()) {
                Some(kept) => rows.virtual_grid_kept_item(record_key(h, id, kept)),
                None => rows,
            }
        }
        None => rows.growth(growth).virtual_rows(count, est, slot_keys(id), build_row),
    };
    let rows = rows.virtual_rows_version(ver ^ (drag_revision << 40));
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
        let columns = item_width.map(|width| kit_core::bindings::columns(pos.viewport[0] - sides, width));
        crate::rows::scrolled(id, &list_key, pos.offset[1], pos.viewport[1], est, columns, count);
        crate::rows::scroll_max(id, pos.max[1]);
        crate::rows::report_range(id, pos.offset[1], pos.viewport[1], est, columns, count);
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
                sc.evict(t.size(), crate::rows::in_a_view(list));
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
    // (A node that offers is here too, for its list to be found as a drag starts.)
    let offers = props.rare.as_ref().is_some_and(|r| r.offer.is_some());
    if offers || t.on_press.is_some() || t.on_long_press.is_some() || t.on_context.is_some() || !t.on_actions.is_empty() {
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

/// Items side by side, in the frame that has a width for the first time or another one (T2395).
#[cfg(test)]
mod grid_tests {
    use kit_core::NodeId;
    use rune::{App, AppSpec, Env, Runtime};

    use crate::live::shared;
    use crate::view::Host;

    const ITEM: f32 = 128.0;
    const LINE: f32 = 136.0;
    const PAD: f32 = 8.0;
    const HEIGHT: f32 = 560.0;

    fn apply(host: &Host, ops: &str) {
        host.program.apply(kit_core::protocol::decode_batch(&format!(r#"{{"ops":{ops}}}"#)).unwrap().ops);
    }

    /// A window of one list, `list`, of `count` items; no frame drawn yet.
    fn window(list: NodeId, count: usize, width: f32) -> Runtime<Host> {
        window_of(list, count, (width, HEIGHT))
    }

    fn window_of(list: NodeId, count: usize, (width, height): (f32, f32)) -> Runtime<Host> {
        let records: Vec<String> = (0..count).map(|i| format!(r#"{{"k":"{i}"}}"#)).collect();
        let host = Host::default();
        apply(&host, &format!(
            r#"[["c",{list},"tlist",{{"id":"grid","estimate":{LINE},"item_width":{ITEM},"key":"k","tw":{{"grow":1,"h":{height},"pt":{PAD},"pr":{PAD},"pb":{PAD},"pl":{PAD}}},
                "template":{{"kind":"view","props":{{"tw":{{"h":{LINE}}}}}}}}}],["rd",{list},0,0,[{}]],["a",0,{list},0]]"#,
            records.join(",")
        ));
        let spec = AppSpec::<Host>::new("grid", (width, height), Host::default, crate::view::view);
        let mut rt = App::new(spec).presence_opt_in(true).headless_runtime((width, height), Env::new(false, 2.0));
        rt.update(move |h, _| *h = host);
        rt
    }

    /// One frame at another width.
    fn resize(rt: &mut Runtime<Host>, width: f32) {
        rt.set_viewport((width, HEIGHT), 2.0);
        rt.frame(1.0 / 60.0);
    }

    /// Item `i`'s place in the frame just drawn, when it is built.
    fn place(rt: &Runtime<Host>, list: NodeId, i: usize) -> Option<[f32; 4]> {
        let key = super::row_key(list, &i.to_string());
        rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key.as_str())).map(|e| e.rect)
    }

    /// The items stand where the list's own width in this frame puts them, all those in view are
    /// there, and the app is told how many a line has.
    fn judge(rt: &Runtime<Host>, list: NodeId, count: usize, width: f32) {
        let inner = width - 2.0 * PAD;
        let columns = ((inner / ITEM) as usize).max(1);
        let share = inner / columns as f32;
        let (first, last, told) = shared().ranges[&list];
        assert_eq!(told, Some(columns), "told, at {width}");
        assert!(last > first || count == 0, "nothing in view at {width}");
        let top = PAD - shared().scrolls[&list][1];
        for i in first..last {
            let [x, y, w, _] = place(rt, list, i).unwrap_or_else(|| panic!("item {i} is not there at {width}"));
            let left = PAD + (i % columns) as f32 * share + (share - ITEM).max(0.0) / 2.0;
            let above = top + (i / columns) as f32 * LINE;
            assert!((x - left).abs() < 0.51 && (y - above).abs() < 0.51 && (w - ITEM).abs() < 0.51, "item {i} at {x},{y}, {w} wide, and not at {left},{above}, in a list {width} wide");
        }
    }

    /// Widths around each number of items a line can hold: just too narrow, an exact fit, more.
    fn widths() -> impl Iterator<Item = f32> {
        (1..=24).flat_map(|n| [-0.5, 0.0, 0.5, 40.0, 97.5].map(|more| n as f32 * ITEM + 2.0 * PAD + more))
    }

    #[test]
    fn the_first_frame_has_every_item_in_its_place() {
        rune::credentials::scoped_headless(|| {
            for width in [100.0, 144.0, 400.0, 527.5, 528.0, 1213.0, 3840.0] {
                for count in [1, 38, 10_000] {
                    let mut rt = window(7001, count, width);
                    rt.frame(0.0);
                    judge(&rt, 7001, count, width);
                }
            }
        });
    }

    #[test]
    fn a_frame_of_another_width_has_its_own_lines() {
        rune::credentials::scoped_headless(|| {
            let mut rt = window(7002, 10_000, 700.0);
            rt.frame(0.0);
            for width in widths().chain(widths().collect::<Vec<_>>().into_iter().rev()) {
                resize(&mut rt, width);
                judge(&rt, 7002, 10_000, width);
            }
        });
    }

    #[test]
    fn items_of_another_width_have_their_lines_at_once() {
        rune::credentials::scoped_headless(|| {
            let mut rt = window(7003, 10_000, 1200.0);
            rt.frame(0.0);
            for (item_width, columns) in [(96.0, 12), (160.0, 7), (128.0, 9)] {
                rt.update(move |h, _| apply(h, &format!(r#"[["u",7003,{{"item_width":{item_width}}}]]"#)));
                rt.frame(1.0 / 60.0);
                assert_eq!(shared().ranges[&7003].2, Some(columns));
                let [first, second] = [0, columns].map(|i| place(&rt, 7003, i).unwrap());
                assert_eq!((first[0], second[1] - first[1]), (second[0], LINE), "item {columns} begins the second line");
            }
        });
    }

    #[test]
    fn what_the_person_was_at_keeps_its_height_in_the_view() {
        rune::credentials::scoped_headless(|| {
            // Nine in a line, scrolled so that line 30 is the first in view: items 270 on.
            for (kept, held) in [(None, 270), (Some(292), 292), (Some(5000), 270)] {
                for width in [900.0, 500.0, 1700.0] {
                    let mut rt = window(7004, 10_000, 1200.0);
                    rt.frame(0.0);
                    if let Some(kept) = kept {
                        rt.update(move |h, _| apply(h, &format!(r#"[["u",7004,{{"kept_key":"{kept}"}}]]"#)));
                    }
                    rt.update(|_, tx| tx.scroll_to_y("grid", PAD + 30.0 * LINE));
                    rt.frame(1.0 / 60.0);
                    rt.frame(1.0 / 60.0);
                    let was = place(&rt, 7004, held).unwrap();
                    resize(&mut rt, width);
                    let now = place(&rt, 7004, held).unwrap_or_else(|| panic!("item {held} is not there at {width}"));
                    assert!((now[1] - was[1]).abs() < 0.51, "item {held} was at {} and is at {}, {width} wide, with {kept:?} kept", was[1], now[1]);
                    judge(&rt, 7004, 10_000, width);
                }
            }
        });
    }

    #[test]
    fn a_view_of_many_items_builds_none_of_them_again() {
        rune::credentials::scoped_headless(|| {
            let mut rt = window_of(7006, 10_000, (3840.0, 2900.0));
            // The items the renderer has around the view, each with the node it was built as.
            let built = |rt: &Runtime<Host>| -> Vec<(String, Option<NodeId>)> {
                let start = super::row_key(7006, "");
                super::SCRATCH.with(|s| {
                    let rows = &s.borrow()[&7006].rows;
                    rt.elements().into_iter().filter_map(|e| Some(e.key.as_deref()?.strip_prefix(&start)?.to_string())).map(|k| (k.clone(), rows.get(&k).map(|r| r.0))).collect()
                })
            };
            rt.frame(0.0);
            // Away from both ends, where items are built above the view and below it, over several frames.
            rt.update(|_, tx| tx.scroll_to_y("grid", 150.0 * LINE));
            for _ in 0..60 {
                rt.frame(1.0 / 60.0);
            }
            let first = built(&rt);
            assert!(first.len() > super::KEEP_ROWS, "{} built: a smaller view than this is about", first.len());
            for _ in 0..3 {
                // The view runs again, as with any change in the window.
                rt.update(|_, _| {});
                rt.frame(1.0 / 60.0);
            }
            let now = built(&rt);
            let again = first.iter().zip(&now).filter(|(was, is)| was.1.is_none() || was != is).count();
            assert_eq!((now.len(), again), (first.len(), 0), "of {} built, {again} were let go or built again", first.len());
        });
    }

    #[test]
    fn a_grid_at_its_top_stays_there() {
        rune::credentials::scoped_headless(|| {
            let mut rt = window(7005, 10_000, 1200.0);
            rt.update(|h, _| apply(h, r#"[["u",7005,{"kept_key":"20"}]]"#));
            rt.frame(0.0);
            resize(&mut rt, 500.0);
            assert_eq!(shared().scrolls[&7005][1], 0.0);
            judge(&rt, 7005, 10_000, 500.0);
        });
    }
}
