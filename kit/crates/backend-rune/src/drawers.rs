//! What draws a root of the tree: a window (windows.rs) or a shell surface (shell.rs), each with a
//! state of its own (host.rs). An update, a redraw and a request find either the same way.

use kit_core::NodeId;
use rune::{AppHandle, OverlayHandle, Tx};

use crate::host::{Host, Slot};
use crate::{shell, windows};

#[derive(Clone)]
pub(crate) enum Drawer {
    Surface(OverlayHandle<Host>),
    Window(AppHandle<Host>),
}

impl Drawer {
    /// `f` runs in its state, after what was queued before it; true: it is drawn again.
    pub fn update_if(&self, f: impl FnOnce(&mut Host, &mut Tx) -> bool + Send + 'static) {
        match self {
            Drawer::Surface(o) => o.update_if(f),
            Drawer::Window(w) => w.update_if(f),
        }
    }
}

/// One more frame of the surface or window `slot`, drawn even with nothing changed (present.rs):
/// something told to the compositor goes with its commit.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn draw_anyway(slot: Slot) {
    let Some(d) = of_slot(slot) else { return };
    d.update_if(|_h: &mut Host, tx: &mut Tx| {
        tx.after_presented(|_h: &mut Host, _o, _tx: &mut Tx| {});
        true
    });
}

/// The surface or window that draws `root`. None: the app's own state does, or nothing.
pub(crate) fn drawing(root: NodeId) -> Option<Drawer> {
    if shell::active() { shell::drawing(root).map(Drawer::Surface) } else { windows::drawing(root).map(Drawer::Window) }
}

/// The surface or window of this slot, the app's own window too.
pub(crate) fn of_slot(slot: Slot) -> Option<Drawer> {
    if shell::active() { shell::of_slot(slot).map(Drawer::Surface) } else { windows::of_slot(slot).map(Drawer::Window) }
}

/// Every surface, or every open window but the app's own, whose state is the app's (host.rs).
pub(crate) fn others() -> Vec<Drawer> {
    if shell::active() { shell::all().into_iter().map(Drawer::Surface).collect() } else { windows::others().into_iter().map(Drawer::Window).collect() }
}

/// Every surface, or every open window, but `slot` is drawn again.
pub(crate) fn redraw_others(slot: Slot) {
    let slots = if shell::active() { shell::slots() } else { windows::open() };
    for d in slots.into_iter().filter(|s| *s != slot).filter_map(of_slot) {
        d.update_if(|_, _| true);
    }
}

/// Each takes what the batches left it. Asked right after a batch is queued: the app's state then
/// applies it and the others take their shares in one turn of the loop. Asked only once it is applied,
/// they would wait for the next turn, a frame later while something moves.
pub(crate) fn take_shares() {
    others().iter().for_each(take_share);
}

pub(crate) fn take_share(d: &Drawer) {
    d.update_if(|h: &mut Host, tx: &mut Tx| h.take_share(tx));
}
