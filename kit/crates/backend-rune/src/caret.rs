//! Where the caret of each text field is, told to an app that listens (`selection`,
//! docs/protocol.md) and kept for the one that asks (the `caret` request).
//!
//! The renderer tells of a selection in read-only text, never of a field's caret. A field draws
//! its caret from its editor each time the view runs, and a caret that moves runs the view, so the
//! editors are read at the end of each run: typing, the arrows, a press, undo and a text the app
//! gave are all seen there, once a frame at most, and nothing is sent while the view is built.

use kit_core::document::marked_offset;
use kit_core::props::utf16_range;
use kit_core::protocol::{Event, listen};

use crate::live::shared;
use crate::view::Host;

/// Called at the end of the window's view. A field's first place is kept and not told: the app
/// gave it, or it is the text's end.
pub(crate) fn tell(h: &Host) {
    let mut moved = Vec::new();
    {
        let mut seen = h.carets.borrow_mut();
        let mut sh = shared();
        let tree = h.tree();
        for (&id, edit) in &h.editors {
            let Some(p) = tree.nodes.get(&id).map(|n| &n.props) else { continue };
            // A secure field says nothing about its text, where its caret is included.
            if p.secure {
                seen.remove(&id);
                sh.carets.remove(&id);
                sh.caret_rects.remove(&id);
                continue;
            }
            // The offsets are counted again only when the caret or the text changed.
            let at = (edit.anchor, edit.focus, tree.inputs.get(&id).map_or(0, |i| i.seq));
            if seen.insert(id, at) == Some(at) {
                continue;
            }
            let range = match tree.inputs.get(&id).filter(|i| i.document) {
                Some(i) => utf16_range(&i.value, marked_offset(&i.value, edit.anchor), marked_offset(&i.value, edit.focus)),
                None => utf16_range(&edit.text, edit.anchor, edit.focus),
            };
            if sh.carets.insert(id, range).is_some_and(|before| before != range) && p.listens(listen::SELECTION) {
                moved.push(Event::Selection { id, start: range.0, end: range.1 });
            }
        }
    }
    for e in moved {
        crate::emit(e);
    }
}

/// Called after each drawn frame: where it drew each field's caret, with the keyboard or without,
/// for the `caret` request. With a selection, the end that moves with Shift and an arrow.
pub(crate) fn drawn(rt: &rune::Runtime<Host>) {
    crate::field_edits::frame_drawn(&rt.state);
    crate::field_edits::show_caret(rt);
    crate::place::tell(rt);
    let h = &rt.state;
    if h.editors.is_empty() {
        return;
    }
    // A text the app inserts waits for the end of a composition, which this frame may have drawn.
    // The input method ends it and gives its text as two inputs, and the second may still be held
    // behind the first (busy.rs): then the text waits for one more frame, which is asked for.
    if h.waiting_inserts.iter().any(|(id, _)| !h.editors.get(id).is_some_and(|e| e.is_composing()))
        && let Some(handle) = crate::HANDLE.get()
    {
        let (is_held, root) = (crate::busy::input_waiting(), h.root);
        handle.update_where(move |_| Some(root), move |h, _| is_held || h.insert_waiting());
    }
    let tree = h.tree();
    let rects: Vec<_> = h
        .editors
        .keys()
        .filter_map(|&id| Some((id, tree.nodes.get(&id).filter(|n| !n.props.secure)?)))
        .map(|(id, n)| (id, rt.input_caret(&n.key)))
        .collect();
    let mut sh = shared();
    for (id, rect) in rects {
        match rect {
            Some(r) => sh.caret_rects.insert(id, r),
            None => sh.caret_rects.remove(&id),
        };
    }
}
