//! Elements that follow a drag on the interface thread (`follow`, docs/drags.md; T135).
//!
//! The app places a followed element, as it places anything: on each `track` input it sets the
//! element's place, and its commit comes back a trip later. Meanwhile the element is drawn here,
//! in the frame of the input, at the app's latest placement plus the part of the pointer's travel
//! the app has not answered yet:
//!
//! offset = place(travel now) - place(travel of the input the app last answered)
//!
//! where `place` is the declaration's mapping (axes, limits, steps, grab). The batch that answers
//! an input names it (`Batch::input`, drags.rs); [`answered`] runs where that batch is applied, in
//! the same frame as its layout, so the element never moves twice and never moves back. Once the
//! app has answered the release, the offset is zero: the element is where the app put it,
//! whatever the declaration said.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard};

use kit_core::NodeId;
use kit_core::follow::{Geometry, place};
use kit_core::props::{Axis, Follow};
use rune::{Drag, El, Live, Phase};
use serde_json::{Value, json};

use crate::live::shared;

/// A followed element, as last built.
struct Follower {
    spec: Follow,
    key: String,
    parent: NodeId,
    offset: Live<[f32; 2]>,
}

/// One gesture moving one follower: everything in window points, places in its parent's.
struct Gesture {
    /// The follower's place, size and parent at the press (kit_core::follow).
    geo: Geometry,
    /// The place the app's layout shows: the one it answered last (the press's place before).
    answered: [f32; 2],
    answered_n: u64,
    /// The place each input of the gesture asks for, in order.
    places: VecDeque<(u64, [f32; 2])>,
    latest: u64,
    /// The release's input, once released.
    up: Option<u64>,
}

#[derive(Default)]
struct State {
    followers: HashMap<NodeId, Follower>,
    /// Followers that name a handle, by the handle's `id`.
    by_handle: HashMap<String, Vec<NodeId>>,
    gestures: HashMap<NodeId, Gesture>,
}

static STATE: std::sync::LazyLock<Mutex<State>> = std::sync::LazyLock::new(Default::default);

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap()
}

/// A followed element is built: it is drawn at its offset (no smoothing: the offset is where the
/// pointer is). Its rectangle and its parent's are published (view.rs) for the press.
pub(crate) fn element(e: El, id: NodeId, key: &str, spec: &Follow, parent: NodeId) -> El {
    let offset = shared().offset(id);
    let mut st = state();
    if let Some(old) = st.followers.get(&id).and_then(|f| f.spec.handle.clone()) {
        if let Some(v) = st.by_handle.get_mut(&old) {
            v.retain(|x| *x != id);
        }
    }
    if let Some(h) = &spec.handle {
        let v = st.by_handle.entry(h.clone()).or_default();
        if !v.contains(&id) {
            v.push(id);
        }
    }
    st.followers.insert(id, Follower { spec: spec.clone(), key: key.to_string(), parent, offset: offset.clone() });
    e.live_offset(&offset)
}

fn rect(id: NodeId) -> Option<[f32; 4]> {
    shared().rects.get(&id).map(|l| l.get())
}

fn show(st: &State, id: NodeId, g: &Gesture, now: [f32; 2]) {
    let Some(f) = st.followers.get(&id) else { return };
    let off = [now[0] - g.answered[0], now[1] - g.answered[1]];
    f.offset.snap(off);
    if let Some(name) = &f.spec.value {
        shared().set_value(name, if f.spec.axes == Axis::Y { off[1] } else { off[0] }, true);
    }
}

fn end(st: &mut State, id: NodeId) {
    st.gestures.remove(&id);
    if let Some(f) = st.followers.get(&id) {
        f.offset.snap([0.0, 0.0]);
        if let Some(name) = &f.spec.value {
            shared().set_value(name, 0.0, true);
        }
    }
}

/// A `track` input on `handle` (range.rs), numbered `n`: the followers it moves are drawn where
/// the app will place them, in this frame. `ancestor`: the nearest element around the handle that
/// follows with no handle named; `key`: the handle's `id`.
pub(crate) fn input(handle: NodeId, key: Option<&str>, ancestor: Option<NodeId>, n: u64, d: &Drag) {
    let mut st = state();
    let mut ids: Vec<NodeId> = ancestor.into_iter().collect();
    if let Some(k) = key {
        ids.extend(st.by_handle.get(k).into_iter().flatten().copied());
    }
    if ids.is_empty() {
        return;
    }
    let mut moved = false;
    for id in ids {
        let Some(f) = st.followers.get(&id) else { continue };
        let spec = f.spec.clone();
        let t = [d.dx, d.dy];
        match d.phase {
            Phase::Down => {
                let (Some(r), Some(pr), Some(hr)) = (rect(id), rect(f.parent), rect(handle)) else { continue };
                let off = f.offset.get();
                let start = [r[0] - off[0] - pr[0], r[1] - off[1] - pr[1]];
                // The pointer: where it pressed in the handle (from its left edge), in the parent.
                let at = [hr[0] + d.x, hr[1] + d.y];
                let geo = Geometry {
                    start,
                    size: [r[2], r[3]],
                    parent: [pr[2], pr[3]],
                    press: [at[0] - pr[0], at[1] - pr[1]],
                    rtl: d.direction() == rune::Direction::Rtl,
                };
                let mut g = Gesture {
                    geo,
                    answered: start,
                    answered_n: 0,
                    places: VecDeque::new(),
                    latest: n,
                    up: None,
                };
                let p = place(&spec, &g.geo, [0.0, 0.0]);
                g.places.push_back((n, p));
                show(&st, id, &g, p);
                st.gestures.insert(id, g);
                moved = true;
            }
            Phase::Move | Phase::Up => {
                let Some(mut g) = st.gestures.remove(&id) else { continue };
                // A cancel goes back to the place at the press; the app's answer to it puts the
                // element there too.
                let p = if d.phase == Phase::Up && d.cancelled() { g.geo.start } else { place(&spec, &g.geo, t) };
                g.places.push_back((n, p));
                if g.places.len() > 512 {
                    g.places.pop_front();
                }
                g.latest = n;
                if d.phase == Phase::Up {
                    g.up = Some(n);
                }
                show(&st, id, &g, p);
                st.gestures.insert(id, g);
                moved = true;
            }
        }
    }
    drop(st);
    if moved {
        crate::drags::followed(n);
    }
}

/// The interface thread applied a batch that answers input `n` (lib.rs), in the frame that
/// shows its layout: each gesture's answered place becomes the place of the latest of its inputs
/// up to `n`, and a gesture whose release is answered ends, its element where the app put it.
pub(crate) fn answered(n: u64) {
    let mut st = state();
    if st.gestures.is_empty() {
        return;
    }
    let ids: Vec<NodeId> = st.gestures.keys().copied().collect();
    for id in ids {
        let Some(mut g) = st.gestures.remove(&id) else { continue };
        if g.up.is_some_and(|u| n >= u) {
            st.gestures.insert(id, g);
            end(&mut st, id);
            continue;
        }
        if let Some(&(_, p)) = g.places.iter().rev().find(|(m, _)| *m <= n) {
            g.answered = p;
            g.answered_n = n;
            while g.places.len() > 1 && g.places[1].0 <= n {
                g.places.pop_front();
            }
        }
        let now = g.places.back().map(|x| x.1).unwrap_or(g.answered);
        show(&st, id, &g, now);
        st.gestures.insert(id, g);
    }
}

/// What the inspect interface's `drawn` adds for a followed element (by `id` or key).
pub(crate) fn following(key: &str) -> Option<Value> {
    let st = state();
    let (id, f) = st.followers.iter().find(|(_, f)| f.key == key)?;
    let g = st.gestures.get(id);
    Some(json!({
        "offset": f.offset.get(),
        "latest": g.map(|g| g.latest),
        "answered": g.map(|g| g.answered_n),
        "held": g.is_some_and(|g| g.up.is_none()),
    }))
}

/// Whether an element of this tree follows a drag with no handle named, from `id` up: the
/// follower a tracking element moves by default (view.rs).
pub(crate) fn ancestor(tree: &kit_core::tree::Tree, id: NodeId) -> Option<NodeId> {
    let mut c = id;
    for _ in 0..256 {
        let n = tree.nodes.get(&c)?;
        if n.props.follow.as_ref().is_some_and(|f| f.handle.is_none()) {
            return Some(c);
        }
        if n.parent == c {
            return None;
        }
        c = n.parent;
    }
    None
}
