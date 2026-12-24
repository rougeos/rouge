//! The scale of the display each surface, or the app's window, is on, told to the app when it
//! changes (`displayscale`, docs/protocol.md; the React client's `useDisplayScale`).
//!
//! It is read at each run of the view, which runs again when the scale changes, whether or not the
//! size in points does: a window moved to another display, or its display's scale changed. An
//! off-screen picture has a view of its own and tells nothing: its scale is its spec's.

use std::collections::BTreeMap;
use std::sync::Mutex;

use kit_core::backend::exact_scale;
use kit_core::protocol::Event;
use kit_core::{NodeId, ROOT};

use crate::host::{Host, OWN_WINDOW};

/// The scale last seen for each root. An app takes its window's to be 1 until told, so 1 at the
/// start is not sent. A surface's always is: the app takes it to be the last one's until then.
static SEEN: Mutex<BTreeMap<NodeId, f64>> = Mutex::new(BTreeMap::new());

fn tell(root: NodeId, scale: f64) {
    crate::emit(Event::DisplayScale { scale, root: (root != ROOT).then_some(root) });
}

/// The view of `h` runs at `scale` pixels a point. The app's own window is told as [`ROOT`], whichever
/// element it draws: the app knows one scale for it.
pub(crate) fn seen(h: &Host, scale: f32) {
    let root = if h.slot == OWN_WINDOW { ROOT } else { h.root };
    let scale = exact_scale(scale);
    // Held while it is sent, so that an older one cannot pass it (`connected`).
    let mut all = SEEN.lock().unwrap();
    if all.insert(root, scale).or_else(|| known_untold(root)) != Some(scale) {
        tell(root, scale);
    }
}

/// What the app takes the scale of `root` to be, of itself.
fn known_untold(root: NodeId) -> Option<f64> {
    (root == ROOT).then_some(1.0)
}

/// Roots that are gone take theirs with them (host.rs).
pub(crate) fn forget_deleted(gone: &[NodeId]) {
    SEEN.lock().unwrap().retain(|root, _| !gone.contains(root));
}

/// The app's thread has connected: it is told the scales seen before, if any.
pub(crate) fn connected() {
    for (root, scale) in SEEN.lock().unwrap().iter().filter(|(root, s)| known_untold(**root) != Some(**s)) {
        tell(*root, *scale);
    }
}
