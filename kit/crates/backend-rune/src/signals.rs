//! What a window tells of itself, under the node in it, for whoever has to know since when a person
//! can see it and answer it (T820): that a frame with its content is on the screen (`windowshown`),
//! and that it has the keyboard, or no more (`windowfocus`). Both are said of a node and not of a
//! window: a `<Window>` that takes over an open one hears both for itself, though nothing changes on
//! the screen or at the keyboard.
//!
//! An input that began less than half a second after either says so (`early`, T949): it may have been
//! meant for what was there before, and `mayConfirm` answers no to it. The input is timed as the
//! renderer times it. On Linux that is when the window read it, not when the person made it: one that
//! waited in the queue of a busy app looks later than it was.

use std::time::{Duration, Instant};

use kit_core::NodeId;
use kit_core::protocol::Event;
use rune::{El, PointerButton, PointerEvent, PresentedOutcome, PressActivation, Tx};

use crate::Host;
use crate::drags::wall;
use crate::windows;

/// How long a window has been there, and has had the keyboard, before an input in it can confirm.
const SETTLED: Duration = Duration::from_millis(500);

/// Since when each holds, on the clock that input is timed by.
#[derive(Default)]
pub(crate) struct Signals {
    /// The node whose first frame has been asked about.
    asked: Option<NodeId>,
    shown: Option<(NodeId, Instant)>,
    focused: Option<(NodeId, Instant)>,
    /// The pointer came into the window, and is there.
    entered: Option<Instant>,
    /// The pointer's last press in the window as it went down, and the one before it.
    down: Option<Down>,
    down_before: Option<Down>,
}

/// An input as it began.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Down {
    at: Instant,
    /// Since when the window had the keyboard as it came, or the pointer for a press without the keyboard,
    /// and which of the two it is. None: it had neither, and assistive technology pressed.
    since: Option<(Instant, &'static str)>,
}

impl Signals {
    /// A press of the pointer goes down. Two observers may hear one press. `is_without_keyboard`: the window
    /// did not have it as the press came. The person may well mean it: the first click on an inactive window
    /// acts (D213). But it can also be the second press of a double press that closed what was over this
    /// window: the pointer has to have been in it for as long.
    fn goes_down(&mut self, at: Instant, is_without_keyboard: bool) {
        if self.down.is_some_and(|last| last.at == at) {
            return;
        }
        let since = if is_without_keyboard { Some((self.entered.unwrap_or(at), "pointer")) } else { self.keyboard() };
        self.down_before = self.down.replace(Down { at, since });
    }

    fn keyboard(&self) -> Option<(Instant, &'static str)> {
        self.focused.map(|(_, at)| (at, "focus"))
    }

    /// Whether a press that arrived at `at`, and that the renderer calls the one that activates the window,
    /// came to it without the keyboard. On macOS the system says so itself, and tells the press after the
    /// keyboard's coming. Elsewhere the order of the two is all there is: our compositor sends the press
    /// first, and both may have come by the time the press is handled. A desktop that gives the keyboard first
    /// proves nothing, and the press is held to the keyboard's time. So is one in a window whose popup had it.
    fn is_before_keyboard(&self, at: Instant) -> bool {
        cfg!(target_os = "macos") || self.focused.is_none_or(|(_, since)| since >= at)
    }

    /// The input that arrived at `at`, as it began: `presses` is its place in a run of quick presses, 0 for
    /// a key and for assistive technology. A double press counts from its first press, and each that follows
    /// from the one before it, so that a person who presses on gets through.
    fn began(&self, presses: u32, at: Instant) -> Down {
        let down = match presses {
            0 => None,
            1 => self.down,
            _ => self.down_before.or(self.down),
        };
        down.unwrap_or(Down { at, since: self.keyboard() })
    }

    /// Why an input that began as `down` is too early to confirm something in `node`.
    fn early(&self, node: NodeId, down: Down) -> Option<&'static str> {
        let is_new = |since: Instant| down.at.saturating_duration_since(since) < SETTLED;
        if self.shown.filter(|(n, _)| *n == node).is_none_or(|(_, at)| is_new(at)) {
            return Some("shown");
        }
        down.since.filter(|(at, _)| is_new(*at)).map(|(_, why)| why)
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

/// Notes each press of the pointer in `e` as it goes down, for [`early`]: a press is told to the app as
/// it is let go. For the window's root, and for what the root hears no press of: a dialog, and an overlay
/// in a surface of its own (`is_window` false), where the renderer knows nothing of the window's keyboard.
pub(crate) fn notes_presses(e: El, is_window: bool) -> El {
    e.on_any_press(move |h: &mut Host, _: PointerButton, _: PointerEvent, tx: &mut Tx| {
        let at = arrived(tx);
        let is_activating = is_window && tx.press_activation() == Some(PressActivation::Activating);
        h.signals.goes_down(at, is_activating && h.signals.is_before_keyboard(at));
        tx.live_only();
    })
}

/// Notes since when the pointer is in the window, for the same.
pub(crate) fn notes_pointer(root: El) -> El {
    root.on_hover_change(|h: &mut Host, is_in: bool, tx: &mut Tx| {
        h.signals.entered = is_in.then(|| arrived(tx));
        tx.live_only();
    })
}

/// When the input being handled arrived. A popup's surface gives its input no time, nor does assistive
/// technology.
fn arrived(tx: &Tx) -> Instant {
    tx.input_time().unwrap_or_else(Instant::now)
}

/// Why the input being handled is too early to confirm something in the window of `h`: `shown`, it began
/// less than half a second after the window's content was first on the screen, or before; `focus`, less
/// than that after the window got the keyboard; `pointer`, less than that after the pointer came into a
/// window without the keyboard; `repeat`, it is a held key that came again. `presses` is
/// `tx.press_clicks()` for a press, 1 for one that is still held, 0 for a key and for assistive
/// technology. None in a window that has no node: `mayConfirm` answers no there by itself.
pub(crate) fn early(h: &Host, tx: &Tx, presses: u32) -> Option<&'static str> {
    let node = windows::node_of(h.slot).filter(|_| !crate::shell::active())?;
    let down = h.signals.began(presses, arrived(tx));
    let early = if tx.key_repeat() { Some("repeat") } else { h.signals.early(node, down) };
    crate::trace_window("input", &format!(r#""node":{node},"presses":{presses},"began":{:.1},"early":"{}""#, wall(down.at), early.unwrap_or("no")));
    early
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

    /// A window whose content and keyboard came at the times given, in milliseconds from the first.
    fn window(shown: u64, focused: Option<u64>) -> (Signals, impl Fn(u64) -> Instant) {
        let t = Instant::now();
        let at = move |ms| t + Duration::from_millis(ms);
        (Signals { shown: Some((3, at(shown))), focused: focused.map(|ms| (3, at(ms))), ..Signals::default() }, at)
    }

    #[test]
    fn an_input_confirms_half_a_second_after_the_later_of_the_two() {
        let early = |s: &Signals, at: Instant| s.early(3, s.began(0, at));
        let (s, at) = window(100, Some(140));
        assert_eq!([0, 100, 599].map(|ms| early(&s, at(ms))), [Some("shown"); 3]);
        assert_eq!([600, 639].map(|ms| early(&s, at(ms))), [Some("focus"); 2]);
        assert_eq!([640, 5000].map(|ms| early(&s, at(ms))), [None; 2]);
        // The keyboard long before the content: a window that waited for it.
        let (s, at) = window(900, Some(0));
        assert_eq!([600, 1399, 1400].map(|ms| early(&s, at(ms))), [Some("shown"), Some("shown"), None]);
        // Another node in the same window has not been seen.
        assert_eq!(s.early(5, s.began(0, at(9000))), Some("shown"));
        // Without the keyboard, by assistive technology.
        let (s, at) = window(0, None);
        assert_eq!([499, 500].map(|ms| early(&s, at(ms))), [Some("shown"), None]);
    }

    #[test]
    fn an_early_press_does_not_move_the_time_on() {
        let (mut s, at) = window(0, Some(0));
        for ms in [100, 499] {
            s.goes_down(at(ms), false);
            assert_eq!(s.early(3, s.began(1, at(ms + 80))), Some("shown"));
        }
        s.goes_down(at(500), false);
        assert_eq!(s.early(3, s.began(1, at(580))), None);
    }

    #[test]
    fn a_press_counts_from_its_going_down_and_a_double_press_from_the_first() {
        let (mut s, at) = window(0, Some(0));
        // Let go after the half second, and heard by two observers.
        s.goes_down(at(450), false);
        s.goes_down(at(450), false);
        assert_eq!(s.early(3, s.began(1, at(700))), Some("shown"));
        s.goes_down(at(620), false);
        assert_eq!(s.early(3, s.began(1, at(700))), None);
        assert_eq!(s.early(3, s.began(2, at(700))), Some("shown"));
        // A third in the run counts from the second.
        s.goes_down(at(800), false);
        assert_eq!(s.early(3, s.began(3, at(850))), None);
        // A key and assistive technology have nothing to do with the pointer's.
        assert_eq!(s.early(3, s.began(0, at(499))), Some("shown"));
    }

    #[test]
    fn a_press_without_the_keyboard_is_held_to_the_pointers_coming() {
        let (mut s, at) = window(0, None);
        s.entered = Some(at(1400));
        s.goes_down(at(1899), true);
        assert_eq!(s.early(3, s.began(1, at(1980))), Some("pointer"));
        // The keyboard comes with the press, as a first click gives it.
        s.goes_down(at(1900), true);
        s.focus(Some(3), true, at(1980));
        assert_eq!(s.early(3, s.began(1, at(1981))), None);
        // The next press has the keyboard, and is held to that.
        s.goes_down(at(2400), false);
        assert_eq!(s.early(3, s.began(1, at(2450))), Some("focus"));
        s.goes_down(at(2480), false);
        assert_eq!(s.early(3, s.began(1, at(2550))), None);
        // Read together with the keyboard's coming, which is handled first.
        #[cfg(not(target_os = "macos"))]
        {
            let (s, at) = window(0, Some(1000));
            assert_eq!([900, 1000, 1001].map(|ms| s.is_before_keyboard(at(ms))), [true, true, false]);
        }
        // Where nothing says that the pointer came, as for a finger.
        let (mut s, at) = window(0, None);
        s.goes_down(at(5000), true);
        assert_eq!(s.early(3, s.began(1, at(5080))), Some("pointer"));
        // The keyboard is gone again as the press is let go: it is held to what it was as it went down.
        let (mut s, at) = window(0, Some(1000));
        s.goes_down(at(1100), false);
        s.focus(Some(3), false, at(1150));
        assert_eq!(s.early(3, s.began(1, at(1200))), Some("focus"));
    }
}
