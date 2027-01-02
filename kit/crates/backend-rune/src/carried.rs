//! What leaves a window by a drag and what comes in by one (`offer`, `takes`; T1627). The drag
//! itself is the renderer's: the picture under the pointer, the system's transfer and its end.

use std::path::PathBuf;

use kit_core::NodeId;
use kit_core::props::{Offer, Props, Taken};
use kit_core::protocol::{Event, listen};
use rune::el::El;
use rune::{DragItem, DragOutcome, Tx};

use crate::host::Host;
use crate::{emit, own_drag};

/// `e`, from which a drag carries the node's offer, when it has one. From a selected row of a
/// template list it carries every selected row's. The program hears when it begins and ends
/// ([`own_drag`]).
pub(crate) fn offered(e: El, id: NodeId, p: &Props) -> El {
    let Some(offer) = p.rare.as_ref().and_then(|r| r.offer.clone()) else { return e };
    let is_row = crate::template::is_row(id);
    if !(p.selected && is_row) && carrying(&offer).is_empty() {
        return e;
    }
    e.drag_out(move |h: &Host| {
        // Of a template row the row says whether it is selected, also where what offers is a part
        // of it (a table's icon and name).
        let is_selection = is_row && crate::template::is_selected_row(h, id);
        let all = if is_selection { crate::template::selected_offer(h, id)? } else { offer.clone() };
        let item = carrying(&all);
        (!item.is_empty()).then(|| {
            own_drag::began(h, id, &all);
            item
        })
    })
    .on_drag_start(move |_h: &mut Host, tx: &mut Tx| {
        own_drag::started(id);
        tx.live_only();
    })
    .on_drag_end(move |_h: &mut Host, outcome: DragOutcome, tx: &mut Tx| {
        let is_dropped = matches!(outcome, DragOutcome::Copied | DragOutcome::Moved | DragOutcome::Linked);
        own_drag::ended(id, is_dropped);
        tx.live_only();
    })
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
