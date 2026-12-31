//! Whether one of the app's windows is the one in front: while it is, the app's two threads ask for a
//! fast core (kit_core::turns; docs/threads.md). A window is in front by the display server's word, and
//! where that says nothing while it, or a popup of it, holds the keyboard (activation.rs says which).
//!
//! Not the look of activation.rs: a window looks active before anything is said of it, so an app that
//! opens behind would ask. The desktop's own pieces (shell.rs) never ask: a bar is in front of nothing.
//!
//! All of it on the drawing thread.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;

use crate::host::{OWN_WINDOW, Slot};

thread_local! {
    /// The windows in front: one, or for a moment two, while the display server tells a switch.
    static IN_FRONT: RefCell<HashSet<Slot>> = RefCell::default();
    static IS_ASKED: Cell<bool> = const { Cell::new(false) };
}

/// The window `slot` came to the front, or is not there any more: left, closed or hidden.
pub(crate) fn set(slot: Slot, is_front: bool) {
    if crate::shell::active() {
        return;
    }
    IN_FRONT.with_borrow_mut(|windows| if is_front { windows.insert(slot) } else { windows.remove(&slot) });
    if is_front || !IS_ASKED.get() {
        return settle();
    }
    // Given back only once what came with this is heard: a switch between two windows of the app takes
    // the front from one before it gives it to the other. The app's own state is there as long as the app.
    match crate::drawers::of_slot(OWN_WINDOW) {
        Some(drawer) => drawer.update_if(|_h, _tx| {
            settle();
            false
        }),
        None => settle(),
    }
}

/// One of the windows in front, where there is one.
pub(crate) fn one() -> Option<Slot> {
    IN_FRONT.with_borrow(|windows| windows.iter().next().copied())
}

/// Asks or gives back, when the answer is another than the last one.
fn settle() {
    let is_asked = IN_FRONT.with_borrow(|windows| !windows.is_empty());
    if IS_ASKED.replace(is_asked) != is_asked {
        #[cfg(target_os = "linux")]
        kit_core::turns::ask_for_fast_core(is_asked);
        crate::trace_window("fast-core", &format!(r#""asked":{is_asked}"#));
    }
}
