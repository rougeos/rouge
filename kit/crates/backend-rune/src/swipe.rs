//! PROTOTYPE of a design round (T973): a sideways stroke of two fingers that nothing under the
//! pointer can scroll, told to an element that asks for it (the `swipe` prop). What it decides is
//! in docs/proposals/back-swipe.md, "Scroll or swipe": once a stroke, when it has moved 4 points.
//! What the stroke then draws and when it counts is the app's here, so that the values can be tried.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};

use kit_core::NodeId;
use kit_core::props::{Props, Swipe};
use kit_core::protocol::Event;
use rune::{El, GesturePhase, Tx, WheelEvent};

use crate::emit;
use crate::host::Host;

/// The speed at the lift is the travel of this last while, in seconds: fingers that rested before
/// they lifted have none.
const LAST: f64 = 0.06;

/// How far a stroke moves, sideways or up and down, before it is judged. Its first point or two
/// often go another way than the rest.
const JUDGED: f32 = 4.0;

/// Whether a stroke has moved far enough to be judged.
pub(crate) fn is_judged(sum: [f32; 2]) -> bool {
    sum[0].abs() >= JUDGED || sum[1].abs() >= JUDGED
}

/// A stroke that is not judged yet. It scrolls while it goes more up and down than sideways, so
/// that a list waits for nothing, and is held back while it goes more sideways.
#[derive(Default)]
struct Judging {
    /// Its movement since it began.
    sum: [f32; 2],
    /// What of it the scrolling has not been given.
    held: [f32; 2],
    /// Whether the scrolling has moved by any of it.
    has_scrolled: bool,
    /// Whether what is under the pointer could still go right and left, at the first movement.
    room: Option<[bool; 2]>,
    /// When the fingers moved, and by how much sideways.
    recent: VecDeque<(f64, f32)>,
}

/// What a stroke is, from its beginning to its end.
enum Stroke {
    Undecided(Judging),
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

impl Default for Stroke {
    fn default() -> Self {
        Stroke::Undecided(Judging::default())
    }
}

/// What the element does with one event of a stroke.
#[derive(Debug)]
enum Kept {
    /// The element's: nothing scrolls.
    Takes,
    /// The scrolling's, as if no element asked for swipes.
    Gives,
    /// The scrolling is given this, and the element hears what comes.
    Passes(WheelEvent),
}

thread_local! {
    /// The element that was last asked, and about an event of which time: one further out that is
    /// asked about the same event leaves the stroke to it.
    static HEARD: Cell<(NodeId, f64)> = const { Cell::new((0, f64::NAN)) };
    /// Whether each sideways scroll area can still move its content right (toward its start) and
    /// left (toward its end).
    static ROOM: RefCell<HashMap<NodeId, [bool; 2]>> = RefCell::default();
    /// The same of all such areas under the pointer, for the event of this time.
    static UNDER: Cell<(f64, [bool; 2])> = const { Cell::new((f64::NAN, [false; 2])) };
    static STROKE: RefCell<Stroke> = RefCell::default();
}

/// Whether a swipe is under way. Escape is then the app's, to take it back, also where what has the
/// keyboard takes every key, as a web page does.
pub(crate) fn is_under_way() -> bool {
    STROKE.with_borrow(|s| matches!(s, Stroke::Swipes { .. }))
}

/// A stroke begins, said by an element inside that may keep its first events: a surface, whose
/// Began can carry movement. An element that swipes would else take what it hears of the stroke
/// later for more of the one before.
pub(crate) fn begins() {
    STROKE.with_borrow_mut(|s| *s = Stroke::default());
}

/// A sideways scroll area says, for each movement over it, whether it can still go that way. The
/// renderer asks the innermost element first, so it speaks before the element that swipes.
pub(crate) fn has_room(e: El, id: NodeId) -> El {
    e.chain_scroll_offset(move |pos| {
        let room = [pos.offset[0] > 0.5, pos.offset[0] < pos.max[0] - 0.5];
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
pub(crate) fn swipes(e: El, id: NodeId, p: &Props) -> El {
    let Some(to) = p.swipe else { return e };
    e.on_wheel(move |_: &mut Host, w: WheelEvent, tx: &mut Tx| {
        if w.notch || w.touch || !w.precise {
            return false;
        }
        let at = w.time.unwrap_or_default();
        let (other, when) = HEARD.get();
        if when == at && other != id {
            return false;
        }
        HEARD.set((id, at));
        match STROKE.with_borrow_mut(|s| step(s, id, to, &w)) {
            Kept::Takes => {
                tx.live_only();
                true
            }
            Kept::Gives => false,
            Kept::Passes(to_scroll) => {
                tx.live_only();
                tx.scroll_wheel_and_listen(to_scroll);
                false
            }
        }
    })
}

/// The event with another movement.
fn moved(w: &WheelEvent, by: [f32; 2]) -> WheelEvent {
    let mut w = *w;
    [w.dx, w.dy] = by;
    w
}

fn tell(id: NodeId, phase: &'static str, travel: [f32; 2], speed: f32) {
    emit(Event::Swipe { id, phase, x: travel[0], y: travel[1], speed })
}

/// The speed sideways at the lift.
fn speed(recent: &VecDeque<(f64, f32)>, at: f64) -> f32 {
    recent.iter().filter(|(t, _)| at - t <= LAST).map(|(_, dx)| dx).sum::<f32>() / LAST as f32
}

/// One event of a stroke.
fn step(s: &mut Stroke, id: NodeId, to: Swipe, w: &WheelEvent) -> Kept {
    if w.momentum {
        return if matches!(s, Stroke::Over) { Kept::Takes } else { Kept::Gives };
    }
    if w.phase == GesturePhase::Began {
        *s = Stroke::default();
    }
    let at = w.time.unwrap_or_default();
    match s {
        Stroke::Undecided(_) => judge(s, id, to, w),
        Stroke::Scrolls => Kept::Gives,
        Stroke::Over => Kept::Takes,
        Stroke::Swipes { travel, recent } => {
            if w.dx != 0.0 || w.dy != 0.0 {
                *travel = [travel[0] + w.dx, travel[1] + w.dy];
                recent.push_back((at, w.dx));
                tell(id, "move", *travel, 0.0);
            }
            if w.phase == GesturePhase::Ended {
                tell(id, if w.cancelled { "cancel" } else { "end" }, *travel, speed(recent, at));
                *s = Stroke::Over;
            }
            Kept::Takes
        }
    }
}

/// An event of a stroke that is not judged yet.
fn judge(s: &mut Stroke, id: NodeId, to: Swipe, w: &WheelEvent) -> Kept {
    let Stroke::Undecided(j) = s else { return Kept::Gives };
    let at = w.time.unwrap_or_default();
    let is_end = w.phase == GesturePhase::Ended;
    let moves = w.dx != 0.0 || w.dy != 0.0;
    // Nothing has moved yet: every element under the pointer hears it, as of any wheel.
    if !moves && j.room.is_none() {
        return Kept::Gives;
    }
    let (when, under) = UNDER.get();
    let room = *j.room.get_or_insert(if when == at { under } else { [false; 2] });
    j.sum = [j.sum[0] + w.dx, j.sum[1] + w.dy];
    if moves {
        j.recent.push_back((at, w.dx));
    }
    let [x, y] = j.sum;
    let is_right = x > 0.0;
    let can_run = to == Swipe::Both || to == if is_right { Swipe::Back } else { Swipe::Forward };
    let can_swipe = x != 0.0 && !room[usize::from(!is_right)] && can_run;
    let is_sideways = x.abs() > y.abs();
    let given = [j.held[0] + w.dx, j.held[1] + w.dy];
    if is_sideways && can_swipe && is_judged(j.sum) {
        let (travel, recent, has_scrolled) = (j.sum, std::mem::take(&mut j.recent), j.has_scrolled);
        tell(id, "begin", [0.0; 2], 0.0);
        tell(id, "move", travel, 0.0);
        if is_end {
            tell(id, if w.cancelled { "cancel" } else { "end" }, travel, speed(&recent, at));
            *s = Stroke::Over;
        } else {
            *s = Stroke::Swipes { travel, recent };
        }
        if !has_scrolled {
            return Kept::Takes;
        }
        // The scrolling lets go of what it moved by: no glide, no stretch.
        let mut cancel = moved(w, [0.0; 2]);
        cancel.phase = GesturePhase::Ended;
        cancel.cancelled = true;
        Kept::Passes(cancel)
    } else if is_judged(j.sum) || (is_sideways && !can_swipe) || is_end {
        let has_held = j.held != [0.0; 2];
        *s = Stroke::Scrolls;
        if has_held { Kept::Passes(moved(w, given)) } else { Kept::Gives }
    } else if is_sideways {
        j.held = given;
        Kept::Passes(moved(w, [0.0; 2]))
    } else {
        j.held = [0.0; 2];
        j.has_scrolled |= given != [0.0; 2];
        Kept::Passes(moved(w, given))
    }
}

#[cfg(test)]
#[path = "swipe_replay.rs"]
mod replay;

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

    /// The movement the scrolling is given of each event, `None` where the element keeps it, and
    /// whether the stroke ends as a swipe.
    fn run(to: Swipe, under: [bool; 2], events: &[(f32, f32)]) -> (Vec<Option<(f32, f32)>>, bool) {
        let mut s = Stroke::default();
        let mut given = vec![];
        let began = event(GesturePhase::Began, 0.0, 0.0, 1.0);
        assert!(matches!(step(&mut s, 1, to, &began), Kept::Gives));
        for (i, &(dx, dy)) in events.iter().enumerate() {
            let at = 2.0 + i as f64 / 100.0;
            UNDER.set((at, under));
            given.push(match step(&mut s, 1, to, &event(GesturePhase::Moved, dx, dy, at)) {
                Kept::Takes => None,
                Kept::Gives => Some((dx, dy)),
                Kept::Passes(w) if w.cancelled => None,
                Kept::Passes(w) => Some((w.dx, w.dy)),
            });
        }
        (given, matches!(s, Stroke::Swipes { .. }))
    }

    fn swipes_of(to: Swipe, under: [bool; 2], events: &[(f32, f32)]) -> bool {
        run(to, under, events).1
    }

    #[test]
    fn judged_when_it_has_moved_4_points() {
        assert!(swipes_of(Swipe::Both, [false; 2], &[(6.0, 2.0)]));
        assert!(swipes_of(Swipe::Both, [false; 2], &[(-6.0, 2.0)]));
        assert!(!swipes_of(Swipe::Both, [false; 2], &[(2.0, 6.0)]), "more down than sideways");
        assert!(!swipes_of(Swipe::Both, [true, false], &[(6.0, 0.0)]), "what is under can still go right");
        assert!(swipes_of(Swipe::Both, [false, true], &[(6.0, 0.0)]), "it can only go left");
        assert!(!swipes_of(Swipe::Forward, [false; 2], &[(6.0, 0.0)]), "nothing to go back to");
        assert!(swipes_of(Swipe::Back, [false; 2], &[(6.0, 0.0)]));
        assert!(!swipes_of(Swipe::Both, [false; 2], &[(3.0, 0.0)]), "not yet");
        assert!(swipes_of(Swipe::Both, [false; 2], &[(3.0, 0.0), (1.0, 0.0)]));
    }

    #[test]
    fn a_first_point_down_then_sideways_swipes() {
        let (given, is_swipe) = run(Swipe::Both, [false; 2], &[(0.0, 1.0), (3.0, 0.0), (6.0, 0.0)]);
        assert!(is_swipe);
        assert_eq!(given, [Some((0.0, 1.0)), Some((0.0, 0.0)), None]);
    }

    #[test]
    fn a_first_point_on_the_slant_then_sideways_swipes() {
        let (given, is_swipe) = run(Swipe::Both, [false; 2], &[(1.0, 1.0), (3.0, 0.0)]);
        assert!(is_swipe);
        assert_eq!(given, [Some((1.0, 1.0)), None]);
    }

    #[test]
    fn a_stroke_up_and_down_scrolls_by_every_movement_as_it_comes() {
        let events = [(0.0, 1.0), (1.0, 1.0), (0.0, 1.0), (0.0, 9.0), (8.0, 0.0)];
        let (given, is_swipe) = run(Swipe::Both, [false; 2], &events);
        assert!(!is_swipe);
        assert_eq!(given, events.map(Some), "also once it goes sideways");
    }

    #[test]
    fn what_was_held_is_given_with_no_movement_lost() {
        let (given, _) = run(Swipe::Both, [false; 2], &[(2.0, 0.0), (0.0, 3.0), (0.0, 5.0)]);
        assert_eq!(given, [Some((0.0, 0.0)), Some((2.0, 3.0)), Some((0.0, 5.0))]);
    }

    #[test]
    fn a_stroke_that_ends_under_4_points_is_nothing() {
        let mut s = Stroke::default();
        assert!(matches!(step(&mut s, 1, Swipe::Both, &event(GesturePhase::Moved, 3.0, 1.0, 1.0)), Kept::Passes(w) if w.dx == 0.0 && w.dy == 0.0));
        assert!(matches!(step(&mut s, 1, Swipe::Both, &event(GesturePhase::Ended, 0.0, 0.0, 1.1)), Kept::Passes(w) if w.dx == 3.0 && w.dy == 1.0));
        assert!(matches!(s, Stroke::Scrolls));
    }

    #[test]
    fn kept_as_judged_to_its_end() {
        let mut s = Stroke::default();
        assert!(matches!(step(&mut s, 1, Swipe::Both, &event(GesturePhase::Began, 0.0, 6.0, 1.0)), Kept::Gives));
        assert!(matches!(step(&mut s, 1, Swipe::Both, &event(GesturePhase::Moved, 9.0, 0.0, 1.1)), Kept::Gives), "it scrolls on");
        assert!(matches!(step(&mut s, 1, Swipe::Both, &event(GesturePhase::Began, 6.0, 0.0, 2.0)), Kept::Takes));
        assert!(matches!(step(&mut s, 1, Swipe::Both, &event(GesturePhase::Moved, 0.0, 9.0, 2.1)), Kept::Takes));
        assert!(matches!(step(&mut s, 1, Swipe::Both, &event(GesturePhase::Ended, 0.0, 0.0, 2.2)), Kept::Takes));
        let mut glide = event(GesturePhase::Moved, 5.0, 0.0, 2.3);
        glide.momentum = true;
        assert!(matches!(step(&mut s, 1, Swipe::Both, &glide), Kept::Takes), "the glide of a swipe scrolls nothing");
    }
}
