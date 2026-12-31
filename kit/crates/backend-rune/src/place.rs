//! A place in a multi-line field's text: told to an app that listens (`texttop`,
//! docs/protocol.md) and taken back by a new field (`scroll_start`'s `text`; T791). It names a line by
//! what it holds, so that it is still right at another width or text size.
//!
//! A new field's line is only known once it is laid out. So it gets an element of its own beside it,
//! which is mounted after that layout and before the frame is drawn: what is scrolled there is in the
//! field's first frame.

use std::cell::Cell;
use std::rc::Rc;

use kit_core::NodeId;
use kit_core::document::{marked_offset, text_offset};
use kit_core::props::{InitialSelection, utf16_range};
use kit_core::protocol::{Event, TextTop, listen};
use rune::{El, TextLine, Tx, el};

use crate::multiline::box_key;
use crate::view::Host;

/// The element that finds the place of field `id`, keyed `key`, while it has one to open at.
pub(crate) fn finder(h: &Host, id: NodeId, key: &str) -> Option<El> {
    h.text_places.contains_key(&id).then(|| {
        // A key of this field's own: a field built under another's key is mounted no second time.
        let finder = el().key(format!("{key}/place-{id}")).pin(Some(0.0), Some(0.0), None, None).w(0.0).h(0.0).inert();
        finder.on_mount(move |h: &mut Host, tx: &mut Tx| open(h, id, tx))
    })
}

/// Scrolls new field `id` to its place.
fn open(h: &mut Host, id: NodeId, tx: &mut Tx) {
    let Some((at, into)) = h.text_places.remove(&id) else { return };
    let (key, byte) = {
        let tree = h.tree();
        let (Some(n), Some(input), Some(edit)) = (tree.nodes.get(&id), tree.inputs.get(&id), h.editors.get(&id)) else { return };
        // The text may be another than the one the place was in: an offset past it is its end, one
        // inside a character its start.
        let value = if input.document { &input.value } else { &edit.text };
        let byte = InitialSelection::utf16(at, at).byte_range(value).0;
        (n.key.clone(), if input.document { text_offset(value, byte) } else { byte })
    };
    let field_top = Rc::new(Cell::new(None));
    let top = field_top.clone();
    tx.read_layout(key.clone(), move |_: &mut Host, rect, _| top.set(rect.map(|r| r[1])));
    tx.text_line(key.clone(), byte, move |_: &mut Host, line: Option<TextLine>, tx| {
        if let (Some(line), Some(top)) = (line, field_top.get()) {
            tx.scroll_to_y(box_key(&key), (line.rect[1] - top + into * line.rect[3]).max(0.0));
        }
    });
}

/// Called after each drawn frame: what is at the top of each field that tells of it. A field's
/// first is kept and not told: the app gave it, or it is the text's start.
pub(crate) fn tell(rt: &rune::Runtime<Host>) {
    let h = &rt.state;
    let mut moved = Vec::new();
    {
        let tree = h.tree();
        let mut seen = h.tops.borrow_mut();
        for (&id, edit) in &h.editors {
            let Some(n) = tree.nodes.get(&id) else { continue };
            if !n.props.multiline || n.props.secure || !n.props.listens(listen::TEXT_TOP) || h.text_places.contains_key(&id) {
                continue;
            }
            let (Some((view, _)), Some((field, _))) = (rt.presented(&box_key(&n.key)), rt.presented(&n.key)) else { continue };
            let top = if view[1] - field[1] < 0.5 {
                None
            } else {
                // Along the middle, where a line that goes on below has no byte of the next.
                let Some(byte) = rt.text_offset_at(&n.key, field[0] + field[2] / 2.0, view[1] + 0.5) else { continue };
                let Some(line) = rt.text_line(&n.key, byte).filter(|l| l.rect[3] > 0.0) else { continue };
                let at = match tree.inputs.get(&id).filter(|i| i.document) {
                    Some(i) => {
                        let b = marked_offset(&i.value, line.start);
                        utf16_range(&i.value, b, b).0
                    }
                    None => utf16_range(&edit.text, line.start, line.start).0,
                };
                Some(TextTop { at, into: (view[1] - line.rect[1]) / line.rect[3] })
            };
            let is_same = |a: Option<TextTop>, b: Option<TextTop>| match (a, b) {
                (Some(a), Some(b)) => a.at == b.at && (a.into - b.into).abs() < 0.02,
                (a, b) => a == b,
            };
            match seen.get(&id) {
                None => {
                    seen.insert(id, top);
                }
                Some(&before) if !is_same(before, top) => {
                    seen.insert(id, top);
                    moved.push(Event::TextTop { id, top });
                }
                Some(_) => {}
            }
        }
    }
    for e in moved {
        crate::emit(e);
    }
}
