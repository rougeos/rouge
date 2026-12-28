//! The size an app gives a window (`<Window size>`, T2309): taken at its first showing
//! (first_content.rs), and again whenever the value changes. The top edge and the horizontal middle
//! stay where the platform lets an app say where its window is; on Wayland the desktop places it
//! (ours: desktop/compositor/src/dialogs.rs, rule 7).
//!
//! It is not the person's size: nothing tells it (resized.rs), and their resize is left alone until
//! the app gives another value.
//!
//! A maximized, tiled or full-screen window is not the app's to size. What it gives meanwhile is
//! taken once the window floats again, if it is still the last.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use rune::{Cx, ResizeAnchor, Tx};

use crate::host::{Host, Slot};

#[derive(Default)]
struct State {
    /// The value as last told: the same one again is no change.
    given: Option<(f32, f32)>,
    /// The window is maximized, tiled or full screen, as its view last saw.
    is_filling: bool,
    /// `given` came while it was, and is to be taken when it floats again.
    waits: bool,
    /// The room its screen gives it, where the renderer has said (at its first showing).
    room: Option<(f32, f32)>,
}

static STATES: Mutex<BTreeMap<Slot, State>> = Mutex::new(BTreeMap::new());

fn states() -> MutexGuard<'static, BTreeMap<Slot, State>> {
    STATES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A further window's goes with it.
pub(crate) fn forget(slot: Slot) {
    states().remove(&slot);
}

/// The room the window's screen gives it.
pub(crate) fn room(slot: Slot, room: Option<(f32, f32)>) {
    states().entry(slot).or_default().room = room;
}

/// The size the window takes for `size`: within the room on its screen, never under its minimum.
fn held(slot: Slot, size: (f32, f32), room: Option<(f32, f32)>) -> (f32, f32) {
    crate::first_content::leaves_a_size(slot);
    crate::content_size::held_size(slot, size, room)
}

/// Whether [`give`] is about to ask the platform for `size`.
pub(crate) fn is_about_to_give(slot: Slot, size: Option<(f32, f32)>) -> bool {
    let all = states();
    let s = all.get(&slot);
    size.is_some() && s.and_then(|s| s.given) != size && !s.is_some_and(|s| s.is_filling) && crate::first_content::is_shown(slot)
}

/// The app gives the window this size, or none any more. After `min_size::give` for the same batch:
/// its minimum may have changed with it. True when the platform was asked for a size.
pub(crate) fn give(slot: Slot, size: Option<(f32, f32)>, tx: &mut Tx) -> bool {
    let (size, room) = {
        let mut all = states();
        let s = all.entry(slot).or_default();
        if s.given == size {
            return false;
        }
        s.given = size;
        s.waits = false;
        // A window not shown yet takes it at its first showing.
        let Some(size) = size.filter(|_| crate::first_content::is_shown(slot)) else { return false };
        tx.set_resize_anchor(ResizeAnchor::Top);
        if s.is_filling {
            s.waits = true;
            return false;
        }
        (size, s.room)
    };
    tx.resize_window_instant(held(slot, size, room));
    true
}

/// The view of the window `slot` runs.
pub(crate) fn seen(slot: Slot, cx: &Cx<Host>) {
    let is_filling = cx.is_maximized() || cx.is_full_screen() || cx.tiled_edges().is_some_and(|e| e.any());
    let due = {
        let mut all = states();
        let s = all.entry(slot).or_default();
        s.is_filling = is_filling;
        (!is_filling && std::mem::take(&mut s.waits)).then_some(()).and(s.given).map(|size| (size, s.room))
    };
    if let Some((size, room)) = due
        && let Some(app) = crate::windows::of_slot(slot)
    {
        let to = held(slot, size, room);
        app.update(move |_, tx| tx.resize_window_instant(to));
    }
}
