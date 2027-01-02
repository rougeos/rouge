//! PROTOTYPE of a design round (T973; brought to the Settings design branch for T372): a sideways stroke of two fingers that nothing under the
//! pointer can scroll, told to an element that asks for it (the `backSwipe` prop). What it decides is
//! in docs/proposals/back-swipe.md, "Scroll or swipe": once a stroke, at its first movement.
//! What the stroke then draws and when it counts is the app's here, so that the values can be tried.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};

use kit_core::NodeId;
use kit_core::props::{BackSwipe, Props};
use kit_core::protocol::Event;
use rune::{El, GesturePhase, Tx, WheelEvent};

use crate::emit;
use crate::host::Host;

/// The speed at the lift is the travel of this last while, in seconds: fingers that rested before
/// they lifted have none.
const LAST: f64 = 0.06;

/// An area this close to an end, in points, is at it. A glide can stop a fraction of a point short,
/// which nobody sees, and the area would take the next stroke to move by that.
const AT_THE_END: f32 = 2.0;

/// What a stroke is, from its first movement to its end.
#[derive(Default)]
enum Stroke {
    #[default]
    Undecided,
    /// It scrolls, or does nothing: not asked again.
    Scrolls,
    Swipes {
        travel: [f32; 2],
        /// When the fingers moved, and by how much sideways.
        recent: VecDeque<(f64, f32)>,
    },
    /// The fingers have lifted: what still comes is the glide, which moves nothing.
    Over,
}

thread_local! {
    /// Whether each sideways scroll area can still move its content right (toward its start) and
    /// left (toward its end).
    static ROOM: RefCell<HashMap<NodeId, [bool; 2]>> = RefCell::default();
    /// The same of all such areas under the pointer, for the event of this time.
    static UNDER: Cell<(f64, [bool; 2])> = const { Cell::new((f64::NAN, [false; 2])) };
    static STROKE: RefCell<Stroke> = RefCell::default();
}

/// A sideways scroll area says, for each movement over it, whether it can still go that way. The
/// renderer asks the innermost element first, so it speaks before the element that swipes.
pub(crate) fn has_room(e: El, id: NodeId) -> El {
    e.chain_scroll_offset(move |pos| {
        let room = [pos.offset[0] > AT_THE_END, pos.offset[0] < pos.max[0] - AT_THE_END];
        ROOM.with_borrow_mut(|r| r.insert(id, room));
    })
    .on_wheel_any(move |w: WheelEvent, _: &mut Tx| {
        let at = w.time.unwrap_or_default();
        let [right, left] = ROOM.with_borrow(|r| r.get(&id).copied().unwrap_or_default());
        let (when, before) = UNDER.get();
        let before = if when == at { before } else { [false; 2] };
        UNDER.set((at, [before[0] || right, before[1] || left]));
        false
    })
}

/// Tells the app of the swipes over the node, when it asks for them.
pub(crate) fn back_swipes(e: El, id: NodeId, p: &Props) -> El {
    let Some(to) = p.back_swipe else { return e };
    e.on_wheel(move |_: &mut Host, w: WheelEvent, tx: &mut Tx| {
        if w.notch || w.touch || !w.precise {
            return false;
        }
        let took = STROKE.with_borrow_mut(|s| step(s, id, to, &w));
        if took {
            tx.live_only();
        }
        took
    })
}

/// One event of a stroke: returns whether the element keeps it.
fn step(s: &mut Stroke, id: NodeId, to: BackSwipe, w: &WheelEvent) -> bool {
    if w.momentum {
        return matches!(s, Stroke::Over);
    }
    if w.phase == GesturePhase::Began {
        *s = Stroke::Undecided;
    }
    let at = w.time.unwrap_or_default();
    let tell = |phase: &'static str, travel: [f32; 2], speed: f32| emit(Event::BackSwipe { id, phase, x: travel[0], y: travel[1], speed });
    if matches!(s, Stroke::Undecided) && (w.dx != 0.0 || w.dy != 0.0) {
        let is_right = w.dx > 0.0;
        let (when, room) = UNDER.get();
        let can_scroll = when == at && room[usize::from(!is_right)];
        let can_run = to == BackSwipe::Both || to == if is_right { BackSwipe::Back } else { BackSwipe::Forward };
        *s = if w.dx.abs() > w.dy.abs() && !can_scroll && can_run {
            tell("begin", [0.0; 2], 0.0);
            Stroke::Swipes { travel: [0.0; 2], recent: VecDeque::new() }
        } else {
            Stroke::Scrolls
        };
    }
    let Stroke::Swipes { travel, recent } = s else { return matches!(s, Stroke::Over) };
    if w.dx != 0.0 || w.dy != 0.0 {
        *travel = [travel[0] + w.dx, travel[1] + w.dy];
        recent.push_back((at, w.dx));
        tell("move", *travel, 0.0);
    }
    if w.phase == GesturePhase::Ended {
        let speed = recent.iter().filter(|(t, _)| at - t <= LAST).map(|(_, dx)| dx).sum::<f32>() / LAST as f32;
        tell(if w.cancelled { "cancel" } else { "end" }, *travel, speed);
        *s = Stroke::Over;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(phase: GesturePhase, dx: f32, dy: f32, time: f64) -> WheelEvent {
        let mut w = WheelEvent::new(dx, dy);
        w.phase = phase;
        w.precise = true;
        w.time = Some(time);
        w
    }

    /// What the element keeps of a stroke's first movement.
    fn first(to: BackSwipe, dx: f32, dy: f32, under: [bool; 2]) -> bool {
        let mut s = Stroke::Over;
        assert!(!step(&mut s, 1, to, &event(GesturePhase::Began, 0.0, 0.0, 1.0)));
        UNDER.set((2.0, under));
        step(&mut s, 1, to, &event(GesturePhase::Moved, dx, dy, 2.0))
    }

    #[test]
    fn decided_at_the_first_movement() {
        assert!(first(BackSwipe::Both, 3.0, 1.0, [false; 2]));
        assert!(first(BackSwipe::Both, -3.0, 1.0, [false; 2]));
        assert!(!first(BackSwipe::Both, 1.0, 3.0, [false; 2]), "more down than sideways");
        assert!(!first(BackSwipe::Both, 3.0, 0.0, [true, false]), "what is under can still go right");
        assert!(first(BackSwipe::Both, 3.0, 0.0, [false, true]), "it can only go left");
        assert!(!first(BackSwipe::Forward, 3.0, 0.0, [false; 2]), "nothing to go back to");
        assert!(first(BackSwipe::Back, 3.0, 0.0, [false; 2]));
    }

    #[test]
    fn kept_as_decided_to_its_end() {
        let mut s = Stroke::Undecided;
        assert!(!step(&mut s, 1, BackSwipe::Both, &event(GesturePhase::Began, 0.0, 2.0, 1.0)));
        assert!(!step(&mut s, 1, BackSwipe::Both, &event(GesturePhase::Moved, 9.0, 0.0, 1.1)), "it scrolls from its first movement on");
        assert!(step(&mut s, 1, BackSwipe::Both, &event(GesturePhase::Began, 2.0, 0.0, 2.0)));
        assert!(step(&mut s, 1, BackSwipe::Both, &event(GesturePhase::Moved, 0.0, 9.0, 2.1)));
        assert!(step(&mut s, 1, BackSwipe::Both, &event(GesturePhase::Ended, 0.0, 0.0, 2.2)));
        let mut glide = event(GesturePhase::Moved, 5.0, 0.0, 2.3);
        glide.momentum = true;
        assert!(step(&mut s, 1, BackSwipe::Both, &glide), "the glide of a swipe scrolls nothing");
    }
}
