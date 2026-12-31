//! What leaves a window by a drag and what comes in by one (`offer`, `takes`; T1627). The drag
//! itself is the renderer's: the picture under the pointer, the system's transfer and its end.

use std::path::PathBuf;

use kit_core::NodeId;
use kit_core::props::{Offer, Props, Taken};
use kit_core::protocol::{Event, listen};
use rune::el::El;
use rune::{DragItem, Tx};

use crate::host::Host;
use crate::emit;

/// `e`, from which a drag carries the node's offer, when it has one. From a selected row of a
/// template list it carries every selected row's.
pub(crate) fn offered(e: El, id: NodeId, p: &Props) -> El {
    let Some(offer) = p.rare.as_ref().and_then(|r| r.offer.as_ref()) else { return e };
    let own = carrying(offer);
    if p.selected && crate::template::is_row(id) {
        e.drag_out(move |h: &Host| crate::template::selected_offer(h, id).map(|all| carrying(&all)).filter(|item| !item.is_empty()))
    } else if own.is_empty() {
        e
    } else {
        e.drag_out_any(move || Some(own.clone()))
    }
}

/// The renderer's form of an offer.
fn carrying(offer: &Offer) -> DragItem {
    let item = offer.files.iter().fold(DragItem::new(), DragItem::file);
    match &offer.text {
        Some(text) => item.text(text.clone()),
        None => item,
    }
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
    if p.listens(listen::DRAG_OVER) {
        e = e.on_drop_hover(move |_h: &mut Host, is_over: bool, tx: &mut Tx| {
            emit(Event::DragOver { id, is_over });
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
