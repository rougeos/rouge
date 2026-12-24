//! What a window tells of itself, under the node in it, for whoever has to know since when a person
//! can see it and answer it (T820, for T949): that a frame with its content is on the screen
//! (`windowshown`), and that it has the keyboard, or no more (`windowfocus`). Both are said of a node
//! and not of a window: a `<Window>` that takes over an open one hears both for itself, though
//! nothing changes on the screen or at the keyboard.

use std::time::Instant;

use kit_core::NodeId;
use kit_core::protocol::Event;
use rune::{PresentedOutcome, Tx};

use crate::Host;
use crate::drags::wall;
use crate::windows;

/// Since when each holds, on the clock that input is timed by.
#[derive(Default)]
pub(crate) struct Signals {
    /// The node whose first frame has been asked about.
    asked: Option<NodeId>,
    shown: Option<(NodeId, Instant)>,
    focused: Option<(NodeId, Instant)>,
}

impl Signals {
    /// Since when a person can answer `node`: its first frame is on the screen and it has the
    /// keyboard, the later of the two. None while one is missing.
    #[allow(dead_code)] // For T949, which holds a gesture's start to it.
    pub(crate) fn answerable_since(&self, node: NodeId) -> Option<Instant> {
        let at = |said: Option<(NodeId, Instant)>| said.filter(|(n, _)| *n == node).map(|(_, at)| at);
        Some(at(self.shown)?.max(at(self.focused)?))
    }

    /// The keyboard as it is now: what to tell, and of which node.
    fn focus(&mut self, node: Option<NodeId>, has_it: bool, now: Instant) -> Option<(NodeId, bool)> {
        let told = self.focused.map(|(n, _)| n);
        let has = node.filter(|_| has_it);
        if told == has {
            return None;
        }
        self.focused = has.map(|n| (n, now));
        // A node that is gone from the window is told nothing more.
        has.map(|n| (n, true)).or_else(|| told.filter(|n| Some(*n) == node).map(|n| (n, false)))
    }
}

/// After a batch: the window of `h` has something to draw for its node. The first frame with it is
/// told once it is on the screen, however long the window is held first (first_content.rs).
pub(crate) fn has_content(h: &mut Host, tx: &mut Tx) {
    let Some(node) = windows::node_of(h.slot).filter(|node| h.signals.asked != Some(*node)) else { return };
    h.signals.asked = Some(node);
    ask(node, tx);
}

fn ask(node: NodeId, tx: &mut Tx) {
    tx.after_presented(move |h: &mut Host, outcome, tx: &mut Tx| {
        if windows::node_of(h.slot) != Some(node) {
            return;
        }
        let (at, shown) = match outcome {
            PresentedOutcome::Presented(Some(at)) => (at, "display"),
            PresentedOutcome::Presented(None) => (Instant::now(), "sent"),
            // A Mac says this of every frame when its display gives no times, as in a virtual machine:
            // asking again would draw frame after frame in a window at rest.
            PresentedOutcome::Discarded if cfg!(target_os = "macos") => (Instant::now(), "sent"),
            // Its window was hidden, or lost what it is drawn with: the next frame, then.
            PresentedOutcome::Discarded => return ask(node, tx),
        };
        h.signals.shown = Some((node, at));
        crate::emit(Event::WindowShown { root: node, ms: wall(at), shown });
        windows::is_on_screen(h, tx);
    });
}

/// The keyboard came to the window of `h` or left it (activation.rs), or a batch put another node in it.
pub(crate) fn focus(h: &mut Host) {
    if crate::shell::active() {
        return;
    }
    let now = Instant::now();
    if let Some((root, on)) = h.signals.focus(windows::node_of(h.slot), h.window_in_use, now) {
        crate::emit(Event::WindowFocus { root, on, ms: wall(now) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn the_keyboard_is_told_of_the_node_in_the_window() {
        let mut s = Signals::default();
        let t = Instant::now();
        // Without it, and before a node is in it, nothing.
        assert_eq!(s.focus(None, true, t), None);
        assert_eq!(s.focus(Some(3), false, t), None);
        assert_eq!(s.focus(Some(3), true, t), Some((3, true)));
        assert_eq!(s.focus(Some(3), true, t), None);
        assert_eq!(s.focus(Some(3), false, t), Some((3, false)));
        assert_eq!(s.focus(Some(3), true, t), Some((3, true)));
        // Another node takes the window over with the keyboard on it: told for itself, the first no more.
        assert_eq!(s.focus(Some(5), true, t), Some((5, true)));
        assert_eq!(s.focus(None, true, t), None);
        assert_eq!(s.focus(Some(7), false, t), None);
    }

    #[test]
    fn a_node_can_be_answered_from_the_later_of_the_two_on() {
        let t = Instant::now();
        let later = t + Duration::from_millis(40);
        let mut s = Signals { shown: Some((3, later)), ..Signals::default() };
        assert_eq!(s.answerable_since(3), None);
        s.focus(Some(3), true, t);
        assert_eq!((s.answerable_since(3), s.answerable_since(5)), (Some(later), None));
        s.focus(Some(3), false, later);
        assert_eq!(s.answerable_since(3), None);
        s.focus(Some(3), true, later + Duration::from_millis(5));
        assert_eq!(s.answerable_since(3), Some(later + Duration::from_millis(5)));
    }
}
