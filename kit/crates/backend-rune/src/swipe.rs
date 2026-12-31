//! A stroke of two fingers along an element (`onSwipe`, docs/scrolling.md, "A swipe along a control"):
//! a slider's.
//!
//! The stroke is the element's when its first movement goes more sideways than up or down, and stays
//! its until the fingers lift: the renderer then asks no one else and scrolls nothing. Any other
//! stroke is left to what is around, and so is one that began elsewhere. A mouse's wheel is not a
//! stroke. Momentum that follows a stroke of the element's moves nothing and is kept; any other
//! momentum is left to what is around.

use std::cell::RefCell;
use std::collections::HashMap;

use kit_core::NodeId;
use kit_core::props::Props;
use kit_core::protocol::{Event, listen};
use rune::{El, GesturePhase, Tx, WheelEvent};

use crate::emit;
use crate::host::Host;

/// Where a stroke that began over an element stands.
#[derive(Clone, Copy)]
enum Stroke {
    /// No movement yet.
    Unmoved,
    /// The element's, with the fingers' travel since it began (window points, rightward).
    Ours(f32),
    Around,
}

/// The strokes as the elements have heard them.
#[derive(Default)]
struct Strokes {
    /// Where the stroke in progress stands, for each element that heard it begin.
    now: HashMap<NodeId, Stroke>,
    /// The element whose stroke lifted last, until the fingers begin another.
    lifted: Option<NodeId>,
}

impl Strokes {
    /// What an event is to element `id`: what it is told, and whether the event is kept from what is
    /// around.
    fn event(&mut self, id: NodeId, w: &WheelEvent) -> (Option<(&'static str, f32)>, bool) {
        if w.momentum {
            return (None, self.lifted == Some(id));
        }
        if w.phase == GesturePhase::Began {
            self.lifted = None;
        }
        let (next, told, is_kept) = step(self.now.get(&id).copied(), w);
        match next {
            Some(next) => self.now.insert(id, next),
            None => self.now.remove(&id),
        };
        if matches!(told, Some(("up", _))) {
            self.lifted = Some(id);
        }
        (told, is_kept)
    }
}

thread_local! {
    // The window's hook and the elements' handlers run on the drawing thread.
    static STROKES: RefCell<Strokes> = RefCell::default();
}

/// The fingers began a stroke, over whatever it is (platform.rs): the one before is no one's now.
pub(crate) fn fingers_began() {
    STROKES.with_borrow_mut(|all| all.lifted = None);
}

/// Which way the fingers went, from the way the content is to go: they are the same with natural
/// scrolling. macOS says whether it is on; elsewhere it is taken to be (our compositor's default).
fn fingers(dx: f32) -> f32 {
    #[cfg(target_os = "macos")]
    if !crate::platform::is_scroll_natural() {
        return -dx;
    }
    dx
}

/// What an event of a stroke is to the element: the phase it is told, with the travel, and whether the event is
/// kept from what is around.
fn step(stroke: Option<Stroke>, w: &WheelEvent) -> (Option<Stroke>, Option<(&'static str, f32)>, bool) {
    let stroke = if w.phase == GesturePhase::Began { Some(Stroke::Unmoved) } else { stroke };
    let is_over = w.phase == GesturePhase::Ended;
    match stroke {
        None => (None, None, false),
        Some(Stroke::Unmoved) if w.dx == 0.0 && w.dy == 0.0 => ((!is_over).then_some(Stroke::Unmoved), None, false),
        Some(Stroke::Unmoved) if w.dx.abs() > w.dy.abs() => {
            let travel = fingers(w.dx);
            ((!is_over).then_some(Stroke::Ours(travel)), Some(("down", travel)), true)
        }
        Some(Stroke::Unmoved | Stroke::Around) => ((!is_over).then_some(Stroke::Around), None, false),
        Some(Stroke::Ours(before)) => {
            let travel = before + fingers(w.dx);
            let told = match is_over {
                true => Some(("up", travel)),
                false => (travel != before).then_some(("move", travel)),
            };
            ((!is_over).then_some(Stroke::Ours(travel)), told, true)
        }
    }
}

/// `e`, which hears the strokes along it when its node listens for them.
pub(crate) fn swiped(e: El, id: NodeId, p: &Props) -> El {
    if !p.listens(listen::SWIPE) || p.disabled {
        return e;
    }
    // For its width, which goes with each event.
    let rect = crate::live::shared().rects.entry(id).or_insert_with(|| rune::Live::new([0.0; 4])).clone();
    e.drawn_rect_into(&rect).on_wheel_any(move |w: WheelEvent, tx: &mut Tx| {
        if !w.precise || w.notch || w.touch {
            return false;
        }
        tx.live_only();
        let (told, is_kept) = STROKES.with_borrow_mut(|all| all.event(id, &w));
        if let Some((phase, dx)) = told {
            emit(Event::Swipe { id, phase, dx, w: rect.get()[2] });
        }
        is_kept
    })
}

/// Elements that are gone have no stroke.
pub(crate) fn forget_deleted(gone: &[NodeId]) {
    STROKES.with_borrow_mut(|all| {
        if !all.now.is_empty() {
            gone.iter().for_each(|id| _ = all.now.remove(id));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What an element is told of a stroke, and which of its events it keeps.
    fn told(events: &[(GesturePhase, f32, f32)]) -> (Vec<(&'static str, f32)>, Vec<bool>) {
        let (mut stroke, mut said, mut kept) = (None, Vec::new(), Vec::new());
        for &(phase, dx, dy) in events {
            let (next, event, is_kept) = step(stroke, &WheelEvent::new(dx, dy).phase(phase).precise(true));
            stroke = next;
            said.extend(event);
            kept.push(is_kept);
        }
        (said, kept)
    }

    use GesturePhase::{Began, Ended, Moved};

    #[test]
    fn a_sideways_stroke_is_the_elements_to_its_end() {
        // Up and down later in it changes nothing, and nor does coming back past where it began.
        let (said, kept) = told(&[(Began, 0.0, 0.0), (Moved, 6.0, 2.0), (Moved, 1.0, 30.0), (Moved, -10.0, 0.0), (Ended, 0.0, 0.0)]);
        assert_eq!(said, [("down", 6.0), ("move", 7.0), ("move", -3.0), ("up", -3.0)]);
        assert_eq!(kept, [false, true, true, true, true]);
    }

    #[test]
    fn a_stroke_up_or_down_is_not_its_even_when_it_turns() {
        let (said, kept) = told(&[(Began, 1.0, 8.0), (Moved, 40.0, 0.0), (Ended, 0.0, 0.0)]);
        assert_eq!(said, []);
        assert_eq!(kept, [false, false, false]);
    }

    #[test]
    fn a_stroke_that_began_elsewhere_is_not_its() {
        let (said, kept) = told(&[(Moved, 40.0, 0.0), (Ended, 0.0, 0.0)]);
        assert_eq!(said, []);
        assert_eq!(kept, [false, false]);
    }

    /// Momentum as macOS sends it after a lift, its own began, movements and end: which of it an element keeps.
    fn momentum(all: &mut Strokes, id: NodeId) -> Vec<bool> {
        [(Began, 0.0, -20.0), (Moved, 0.0, -10.0), (Ended, 0.0, 0.0)]
            .map(|(phase, dx, dy)| {
                let (told, is_kept) = all.event(id, &WheelEvent::new(dx, dy).phase(phase).precise(true).momentum(true));
                assert!(told.is_none(), "momentum moves nothing");
                is_kept
            })
            .to_vec()
    }

    fn stroke(all: &mut Strokes, id: NodeId, events: &[(GesturePhase, f32, f32)]) {
        for &(phase, dx, dy) in events {
            all.event(id, &WheelEvent::new(dx, dy).phase(phase).precise(true));
        }
    }

    const SIDEWAYS: [(GesturePhase, f32, f32); 3] = [(Began, 0.0, 0.0), (Moved, 8.0, 0.0), (Ended, 0.0, 0.0)];
    const UP: [(GesturePhase, f32, f32); 3] = [(Began, 0.0, 0.0), (Moved, 0.0, -8.0), (Ended, 0.0, 0.0)];

    #[test]
    fn momentum_is_kept_only_after_a_stroke_of_the_elements() {
        let mut all = Strokes::default();
        stroke(&mut all, 1, &SIDEWAYS);
        assert_eq!(momentum(&mut all, 1), [true, true, true]);
        assert_eq!(momentum(&mut all, 2), [false, false, false], "another element's");
        // A flick up or down over the element is the panel's, and so is its momentum.
        stroke(&mut all, 1, &UP);
        assert_eq!(momentum(&mut all, 1), [false, false, false]);
    }

    #[test]
    fn momentum_of_a_stroke_that_began_elsewhere_is_left_to_what_is_around() {
        let mut all = Strokes::default();
        // The panel coasts and the element comes under the pointer: it heard no stroke.
        assert_eq!(momentum(&mut all, 1), [false, false, false]);
        // Nor after a stroke of its own, once the fingers have begun another elsewhere.
        stroke(&mut all, 1, &SIDEWAYS);
        all.lifted = None; // `fingers_began`, the window's.
        assert_eq!(momentum(&mut all, 1), [false, false, false]);
    }
}
