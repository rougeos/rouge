//! Which presented frame first showed which rows (docs/backend.md, "Which frame first showed the
//! rows"; T1441). For checks that time an app's start: off unless `KIT_FIRST_ROWS` names a file.
//!
//! For each opening of a window, its first [`FRAMES`] drawn frames are written there, a JSON line
//! each, once the display system has answered for that frame: the rows of the virtual lists as that
//! frame drew them, when its encoding ended and when it was presented. A frame is named by the renderer's
//! own number for it (`FrameEncoded::seq`, as present.rs does), which its presentation carries too.
//!
//! The renderer tells a frame's number first (the encoded hook), then what it drew (the drawn hook),
//! in one turn of the drawing thread, and its presentation in a later one.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;
use std::sync::mpsc::Sender;

use kit_core::protocol::Kind;
use rune::{ElementInfo, FrameOutcome, Runtime};
use serde_json::{Value, json};

use crate::host::Slot;
use crate::view::Host;

/// A second of frames at 60 a second: what comes later is not a first listing.
const FRAMES: u32 = 60;

#[derive(Default)]
struct Window {
    /// Which opening of this window, from 1.
    open: u32,
    /// How many of its frames have been taken.
    taken: u32,
    /// The number of the frame just encoded, until what it drew is read.
    encoded: Option<(u64, f64)>,
    /// The frames read and not yet answered for, by number.
    waiting: BTreeMap<u64, Value>,
}

thread_local! {
    static WINDOWS: RefCell<HashMap<Slot, Window>> = RefCell::new(HashMap::new());
}

fn out() -> Option<&'static Sender<String>> {
    static OUT: OnceLock<Option<Sender<String>>> = OnceLock::new();
    OUT.get_or_init(|| crate::scroll_record::lines_to("KIT_FIRST_ROWS", "kit-first-rows")).as_ref()
}

/// Read as each window's hooks are made, so that a frame of an app without the variable does nothing
/// but test a flag.
pub(crate) fn is_on() -> bool {
    out().is_some()
}

/// A window opens: its frames are counted anew.
pub(crate) fn opened(slot: Slot) {
    if !is_on() {
        return;
    }
    WINDOWS.with(|w| {
        let mut w = w.borrow_mut();
        let w = w.entry(slot).or_default();
        *w = Window { open: w.open + 1, ..Window::default() };
    });
}

pub(crate) fn encoded(slot: Slot, f: &rune::FrameEncoded) {
    if f.outcome() != FrameOutcome::Drawn {
        return;
    }
    WINDOWS.with(|w| {
        if let Some(w) = w.borrow_mut().get_mut(&slot).filter(|w| w.taken < FRAMES) {
            w.taken += 1;
            w.encoded = Some((f.seq(), crate::drags::wall(f.at())));
        }
    });
}

pub(crate) fn drawn(slot: Slot, rt: &Runtime<Host>) {
    let Some((seq, at)) = WINDOWS.with(|w| w.borrow_mut().get_mut(&slot).and_then(|w| w.encoded.take())) else { return };
    let lists = lists(rt.state(), &rt.elements());
    WINDOWS.with(|w| {
        if let Some(w) = w.borrow_mut().get_mut(&slot) {
            let line = json!({"window": crate::windows::key(slot), "open": w.open, "frame": seq, "encodedAt": at, "lists": lists});
            w.waiting.insert(seq, line);
        }
    });
}

pub(crate) fn presented(slot: Slot, p: &rune::FramePresented) {
    let Some(out) = out() else { return };
    WINDOWS.with(|w| {
        let mut w = w.borrow_mut();
        let Some(w) = w.get_mut(&slot) else { return };
        // Answers come in the order the frames were handed over: an earlier one still waiting will
        // get none.
        let later = w.waiting.split_off(&(p.seq() + 1));
        for (seq, mut line) in std::mem::replace(&mut w.waiting, later) {
            let at = p.presented_at().filter(|_| seq == p.seq()).map(crate::drags::wall);
            line["presentedAt"] = json!(at);
            let _ = out.send(line.to_string());
        }
    });
}

/// The virtual lists that have an element in this frame, with the rows each has in it.
fn lists(h: &Host, elements: &[ElementInfo]) -> Vec<Value> {
    let tree = h.tree();
    let Some(window) = elements.first().map(|e| e.rect) else { return Vec::new() };
    let mut found = Vec::new();
    for (&id, n) in tree.nodes.iter().filter(|(_, n)| matches!(n.kind, Kind::VList | Kind::TList)) {
        let is_list = |e: &ElementInfo| e.key.as_deref() == Some(n.key.as_str());
        if !elements.iter().any(is_list) {
            continue;
        }
        let data = tree.lists.get(&id);
        let count = if n.kind == Kind::TList { data.map_or(0, |d| d.records.len()) } else { n.props.count.unwrap_or(0) };
        // Each row's element, by the key the list gave it (a list of rows from the app gives an empty
        // slot another one, which it keeps when the row arrives while it is built).
        let mut slots = HashMap::new();
        for i in 0..count {
            if n.kind == Kind::TList {
                slots.insert(crate::template::slot_key(h, id, i), i);
            } else {
                slots.insert(crate::rows::key(h, id, i), i);
                slots.insert(format!("p{id}-{i}"), i);
            }
        }
        let is_in_list = |e: &ElementInfo| std::iter::successors(e.parent, |&p| elements[p].parent).any(|p| is_list(&elements[p]));
        let mut rows = BTreeMap::new();
        for (at, e) in elements.iter().enumerate() {
            let Some(&i) = e.key.as_ref().and_then(|k| slots.get(k)) else { continue };
            if !is_in_list(e) {
                continue;
            }
            // A template row's element is a slot around the row, which has the row's own look.
            let inner = elements.iter().find(|c| c.parent == Some(at));
            let (key, is_whole, shown) = if n.kind == Kind::TList {
                (data.map(|d| d.key(i)), inner.is_some(), inner.unwrap_or(e))
            } else {
                let is_whole = !crate::rows::is_empty(id, i);
                (crate::rows::inspect_key(h, id, i).filter(|_| is_whole), is_whole, e)
            };
            rows.insert(i, json!({"i": i, "key": key, "whole": is_whole, "seen": is_seen(shown, window)}));
        }
        found.push((n.key.clone(), json!({"id": n.key, "count": count, "rows": rows.into_values().collect::<Vec<_>>()})));
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found.into_iter().map(|(_, list)| list).collect()
}

/// Whether some of the element is on the window's picture: inside its ancestors' clips and the
/// window, not wholly transparent, not on its way out.
fn is_seen(e: &ElementInfo, window: [f32; 4]) -> bool {
    let [x, y, w, h] = e.visible;
    let is_inside = x.max(window[0]) < (x + w).min(window[0] + window[2]) && y.max(window[1]) < (y + h).min(window[1] + window[3]);
    is_inside && e.opacity * e.layer_opacity > 0.0 && !e.exiting
}
