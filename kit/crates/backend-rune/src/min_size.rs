//! The smallest a window may be made, in points: what its `<Window minSize>` gives, else what the app
//! declares (`kit.minSize`), else the framework's default (kit_core::backend::window_min_size).
//!
//! The platform is told, and holds a person's resize to it. What the app asks is held to it here, on
//! every platform. The minimum may change while the window is open: one smaller than the new minimum
//! grows to it.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use kit_core::backend::window_min_size;
use rune::Tx;

use crate::host::Slot;

struct State {
    /// The app's `kit.minSize`.
    declared: Option<(f32, f32)>,
    /// Each window's `minSize`, for those that give one.
    given: BTreeMap<Slot, (f32, f32)>,
    /// The minimums the platform is to be told once the window has a size that is not under them.
    waits: BTreeMap<Slot, (f32, f32)>,
    /// The size the app's windows open at when nothing gives another (`kit.size`).
    opens_at: (f32, f32),
}

static STATE: Mutex<State> = Mutex::new(State { declared: None, given: BTreeMap::new(), waits: BTreeMap::new(), opens_at: (1.0, 1.0) });

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// At the app's start, before its window.
pub(crate) fn start(declared: Option<(f32, f32)>, opens_at: (f32, f32)) {
    *state() = State { declared, given: BTreeMap::new(), waits: BTreeMap::new(), opens_at };
}

/// The smallest the window may be now, or is made with.
pub(crate) fn current(slot: Slot) -> (f32, f32) {
    let s = state();
    window_min_size(s.given.get(&slot).copied().or(s.declared), s.opens_at)
}

/// `size`, or the window's minimum on each side that is under it.
pub(crate) fn at_least(slot: Slot, size: (f32, f32)) -> (f32, f32) {
    let min = current(slot);
    (size.0.max(min.0), size.1.max(min.1))
}

/// The app gives the window this minimum, or none any more; its content is drawn at `drawn` now.
/// Before `first_content::applied` for the same batch: a window not shown yet takes its first size
/// there, and is not asked for one here.
///
/// `defers_minimum`: the app gives the window another size in the same batch (app_size.rs).
/// An animated resize crosses the new minimum on its way there. Setting the limit before then
/// would make the first step jump to the minimum. On macOS even without motion a
/// window under a new minimum grows from its left edge as soon as it is told, and the size that
/// follows would keep that middle: the minimum is then told once the window has that size ([`seen`]),
/// which is not under it. The renderer applies a size at its next frame, and limits before it.
///
/// True when the platform was told of another minimum: a frame is then to be drawn. On Wayland the
/// renderer takes the last one to be out of date, and the window would not come to rest without it.
pub(crate) fn give(slot: Slot, size: Option<(f32, f32)>, drawn: Option<(f32, f32)>, defers_minimum: bool, tx: &mut Tx) -> bool {
    let before = current(slot);
    match size {
        Some(size) => state().given.insert(slot, size),
        None => state().given.remove(&slot),
    };
    let min = current(slot);
    if min == before {
        return false;
    }
    let drawn = drawn.filter(|_| crate::first_content::is_shown(slot));
    if defers_minimum && let Some(drawn) = drawn.filter(|&size| at_least(slot, size) != size) {
        // Let a side whose minimum went down shrink in the meantime.
        tx.set_window_size_limits(Some((min.0.min(drawn.0), min.1.min(drawn.1))), None);
        state().waits.insert(slot, min);
        return true;
    }
    state().waits.remove(&slot);
    tx.set_window_size_limits(Some(min), None);
    if let Some(drawn) = drawn {
        let grown = at_least(slot, drawn);
        if grown != drawn {
            crate::first_content::leaves_a_size(slot);
            tx.resize_window_instant(grown);
        }
    }
    true
}

/// The view of the window `slot` runs, at `size`. If the person took hold of an edge or the
/// app withdrew its size, there is no longer a resize to wait for. Enforce the minimum now.
pub(crate) fn seen(slot: Slot, size: (f32, f32), canceled: bool) {
    let due = {
        let mut s = state();
        let is_due = canceled || s.waits.get(&slot).is_some_and(|min| size.0 >= min.0 - 0.5 && size.1 >= min.1 - 0.5);
        is_due.then(|| s.waits.remove(&slot)).flatten()
    };
    if let Some(min) = due
        && let Some(app) = crate::windows::of_slot(slot)
    {
        app.update(move |_, tx| {
            tx.set_window_size_limits(Some(min), None);
            if canceled && (size.0 < min.0 || size.1 < min.1) {
                tx.resize_window_instant((size.0.max(min.0), size.1.max(min.1)));
            }
        });
    }
}

/// A further window's goes with it.
pub(crate) fn forget(slot: Slot) {
    let mut s = state();
    s.waits.remove(&slot);
    s.given.remove(&slot);
}
