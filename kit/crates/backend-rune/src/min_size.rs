//! The smallest the window may be made, in points: what the open `<Window minSize>` gives, else what
//! the app declares (`kit.minSize`), else the framework's default (kit_core::backend::window_min_size).
//!
//! The platform is told, and holds a person's resize to it. What the app asks is held to it here, on
//! every platform. The minimum may change while the window is open: one smaller than the new minimum
//! grows to it.

use std::sync::{Mutex, MutexGuard, PoisonError};

use kit_core::backend::window_min_size;
use rune::Tx;

struct State {
    /// The app's `kit.minSize`.
    declared: Option<(f32, f32)>,
    /// The open window's `minSize`.
    given: Option<(f32, f32)>,
    /// The size the app's windows open at when nothing gives another (`kit.size`).
    opens_at: (f32, f32),
}

static STATE: Mutex<State> = Mutex::new(State { declared: None, given: None, opens_at: (1.0, 1.0) });

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// At the app's start, before its window: the minimum it is made with.
pub(crate) fn start(declared: Option<(f32, f32)>, opens_at: (f32, f32)) -> (f32, f32) {
    *state() = State { declared, given: None, opens_at };
    current()
}

/// The smallest the window may be now.
pub(crate) fn current() -> (f32, f32) {
    let s = state();
    window_min_size(s.given.or(s.declared), s.opens_at)
}

/// `size`, or the minimum on each side that is under it.
pub(crate) fn at_least(size: (f32, f32)) -> (f32, f32) {
    let min = current();
    (size.0.max(min.0), size.1.max(min.1))
}

/// The open `<Window>` gives this minimum, or none any more; its content is drawn at `drawn` now.
/// Before `first_content::applied` for the same batch: a window not shown yet takes its first size
/// there, and is not asked for one here.
///
/// True when the platform was told of another minimum: a frame is then to be drawn. On Wayland the
/// renderer takes the last one to be out of date, and the window would not come to rest without it.
pub(crate) fn give(size: Option<(f32, f32)>, drawn: Option<(f32, f32)>, tx: &mut Tx) -> bool {
    let before = current();
    state().given = size;
    let min = current();
    if min == before {
        return false;
    }
    tx.set_window_size_limits(Some(min), None);
    if let Some(drawn) = drawn.filter(|_| crate::first_content::is_shown()) {
        let grown = at_least(drawn);
        if grown != drawn {
            crate::first_content::leaves_a_size();
            tx.resize_window_instant(grown);
        }
    }
    true
}

/// A new JavaScript thread has given none yet.
pub(crate) fn connected() {
    if state().given.is_none() {
        return;
    }
    if let Some(h) = crate::HANDLE.get() {
        h.update_if(|_, tx| give(None, None, tx));
    }
}
