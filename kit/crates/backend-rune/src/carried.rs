//! What leaves a window by a drag and what comes in by one (`offer`, `takes`; T1627). The drag
//! itself is the renderer's: the picture under the pointer, the system's transfer and its end.

use std::path::PathBuf;

use kit_core::NodeId;
use kit_core::props::{Props, Taken};
use kit_core::protocol::{Event, listen};
use rune::el::El;
use rune::{DragItem, Tx};

use crate::host::Host;
use crate::emit;

/// `e`, from which a drag carries the node's offer, when it has one.
pub(crate) fn offered(e: El, p: &Props) -> El {
    let Some(offer) = p.rare.as_ref().and_then(|r| r.offer.as_ref()) else { return e };
    let mut item = offer.files.iter().fold(DragItem::new(), DragItem::file);
    if let Some(text) = &offer.text {
        item = item.text(text.clone());
    }
    if item.is_empty() { e } else { e.drag_out_any(move || Some(item.clone())) }
}

/// `e`, taking the forms of a drag that the node says, for a client that listens.
pub(crate) fn taken(mut e: El, id: NodeId, p: &Props) -> El {
    let Some(takes) = p.rare.as_ref().map(|r| &r.takes) else { return e };
    if !p.listens(listen::DROP) {
        return e;
    }
    if takes.contains(&Taken::Files) {
        e = e.on_drop_files(move |_h: &mut Host, paths: &[PathBuf], tx: &mut Tx| {
            emit(Event::Drop { id, files: paths.iter().map(|p| p.clone().into_os_string()).collect(), text: None });
            tx.live_only();
        });
    }
    if takes.contains(&Taken::Text) {
        e = e.on_drop_text(move |_h: &mut Host, text: &str, tx: &mut Tx| {
            emit(Event::Drop { id, files: Vec::new(), text: Some(text.to_string()) });
            tx.live_only();
        });
    }
    e
}
