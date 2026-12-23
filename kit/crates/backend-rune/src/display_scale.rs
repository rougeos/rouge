//! The scale of the display the app's window is on, told to the app when it changes
//! (`displayscale`, docs/protocol.md; the React client's `useDisplayScale`).
//!
//! It is read at each run of the window's view, which runs again when the scale changes, whether
//! or not the window's size in points does: a window moved to another display, or its display's
//! scale changed. The same view draws a shell surface, whose own scale it then is. An off-screen
//! picture has a view of its own and tells nothing: its scale is its spec's.

use std::sync::Mutex;

use kit_core::backend::exact_scale;
use kit_core::protocol::Event;

/// The scale last seen. An app takes it to be 1 until told, so 1 at the start is not sent.
static LAST: Mutex<f64> = Mutex::new(1.0);

/// The view runs at `scale` pixels a point.
pub(crate) fn seen(scale: f32) {
    let scale = exact_scale(scale);
    // Held while it is sent, so that an older one cannot pass it (`connected`).
    let mut last = LAST.lock().unwrap();
    if *last != scale {
        *last = scale;
        crate::emit(Event::DisplayScale { scale });
    }
}

/// The app's thread has connected: it is told the scale seen before, if any.
pub(crate) fn connected() {
    let last = LAST.lock().unwrap();
    if *last != 1.0 {
        crate::emit(Event::DisplayScale { scale: *last });
    }
}
