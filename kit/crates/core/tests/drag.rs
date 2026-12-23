//! A dragged element's constraints, one by one and in order, and where the element is drawn
//! while the app answers late (kit_core::drag).

use kit_core::drag::{
    Area, Axis, Constraint, Draggable, Dragging, Drives, Grab, Length, Measure, Padding, Press, StopsOptions, axis, place, step, step_from,
    stops, stops_with, toward_end, within, within_padded,
};
use kit_core::protocol::decode_batch;
use kit_core::tree::{Effect, Tree};
use serde_json::json;

/// A 40 x 20 element at (100, 50) in a 400 x 300 parent, pressed at its middle: its room is
/// 360 x 280.
const PRESS: Press = Press { place: [100.0, 50.0], size: [40.0, 20.0], parent: [400.0, 300.0], pointer: [120.0, 60.0] };

fn placed(constraints: &[Constraint], travel: [f32; 2]) -> [f32; 2] {
    place(constraints, Grab::WherePressed, &PRESS, travel)
}

fn limits(x: [Option<f32>; 2], y: [Option<f32>; 2]) -> Area {
    Area::Limits { x, y }
}

// The constraints.

#[test]
fn with_no_constraint_it_goes_where_the_pointer_goes() {
    assert_eq!(placed(&[], [-500.0, 900.0]), [-400.0, 950.0]);
}

#[test]
fn axis_holds_the_other_axis_through_the_constraints_after_it() {
    assert_eq!(placed(&[axis(Axis::X)], [30.0, -20.0]), [130.0, 50.0]);
    assert_eq!(placed(&[axis(Axis::Y)], [30.0, -20.0]), [100.0, 30.0]);
    // y is held at 50: neither the limit nor the step moves it.
    let c = [axis(Axis::X), step(30.0), within(limits([None, None], [Some(200.0), None]))];
    assert_eq!(placed(&c, [30.0, -20.0]), [120.0, 50.0]);
}

#[test]
fn step_counts_from_its_start() {
    assert_eq!(placed(&[step(25.0)], [13.0, -20.0]), [125.0, 25.0]);
    assert_eq!(placed(&[axis(Axis::X), step_from(25.0, 10.0)], [13.0, 0.0]), [110.0, 50.0]);
    // A tenth of the room is 36.
    assert_eq!(placed(&[axis(Axis::X), step(Length::Percent(10.0))], [13.0, 0.0]), [108.0, 50.0]);
    assert_eq!(placed(&[step(0.0)], [13.0, 7.0]), [113.0, 57.0]);
}

#[test]
fn stops_takes_the_nearest() {
    assert_eq!(placed(&[axis(Axis::X), stops([0.0, 90.0, 200.0])], [-6.0, 0.0]), [90.0, 50.0]);
    assert_eq!(placed(&[axis(Axis::Y), stops([0.0, 90.0])], [0.0, 30.0]), [100.0, 90.0]);
    let quarters = [0.0, 25.0, 50.0, 75.0, 100.0].map(Length::Percent);
    assert_eq!(placed(&[axis(Axis::X), stops(quarters)], [1000.0, 0.0]), [360.0, 50.0]);
    assert_eq!(placed(&[axis(Axis::X), stops::<f32>([])], [7.0, 0.0]), [107.0, 50.0]);
}

#[test]
fn stops_with_a_distance_leaves_what_is_further() {
    let c = [axis(Axis::X), stops_with([150.0], StopsOptions { distance: Some(8.0), ..Default::default() })];
    assert_eq!(placed(&c, [41.0, 0.0]), [141.0, 50.0]);
    assert_eq!(placed(&c, [42.0, 0.0]), [150.0, 50.0]);
    assert_eq!(placed(&c, [59.0, 0.0]), [159.0, 50.0]);
}

#[test]
fn within_keeps_it_in_its_parent_or_its_limits() {
    assert_eq!(placed(&[within(Area::Parent)], [1000.0, -1000.0]), [360.0, 0.0]);
    // A window below a 28 pt menu bar, free otherwise.
    assert_eq!(placed(&[within(limits([None, None], [Some(28.0), None]))], [-500.0, -100.0]), [-400.0, 28.0]);
    let padding = Padding { start: 10.0, end: 20.0, top: 30.0, bottom: 40.0 };
    assert_eq!(placed(&[within_padded(Area::Parent, padding)], [-1000.0, -1000.0]), [10.0, 30.0]);
    assert_eq!(placed(&[within_padded(Area::Parent, padding)], [1000.0, 1000.0]), [340.0, 240.0]);
}

#[test]
fn an_element_larger_than_its_area_keeps_its_start_and_top_inside() {
    let press = Press { size: [500.0, 400.0], ..PRESS };
    assert_eq!(place(&[within(Area::Parent)], Grab::WherePressed, &press, [-300.0, -300.0]), [0.0, 0.0]);
}

#[test]
fn a_center_grab_jumps_only_from_outside_the_element() {
    let at = |pointer: [f32; 2], travel: f32| place(&[axis(Axis::X)], Grab::Center, &Press { pointer, ..PRESS }, [travel, 0.0]);
    assert_eq!(at([105.0, 60.0], 0.0), [100.0, 50.0]);
    assert_eq!(at([300.0, 60.0], 0.0), [280.0, 50.0]);
    assert_eq!(at([300.0, 60.0], -10.0), [270.0, 50.0]);
}

// Their order.

#[test]
fn where_two_disagree_the_last_one_wins() {
    let near = StopsOptions { distance: Some(20.0), ..Default::default() };
    let stop = || stops_with([-10.0], near);
    let limit = || within(limits([Some(0.0), None], [None, None]));
    // Asked for 5: the stop at -10 is near enough, and outside the limit.
    assert_eq!(placed(&[axis(Axis::X), stop(), limit()], [-95.0, 0.0]), [0.0, 50.0]);
    assert_eq!(placed(&[axis(Axis::X), limit(), stop()], [-95.0, 0.0]), [-10.0, 50.0]);
    // Two limits: a window that may leave the parent's sides, but never go above the menu bar.
    let menu_bar = || within(limits([None, None], [Some(28.0), None]));
    assert_eq!(placed(&[within(Area::Parent), menu_bar()], [0.0, -500.0]), [100.0, 28.0]);
    assert_eq!(placed(&[menu_bar(), within(Area::Parent)], [0.0, -500.0]), [100.0, 28.0]);
}

/// A 1 pt divider in a 401 pt split view, its first pane 120 pt or more and its second 100, which
/// collapses once the pointer is past half of the first pane's minimum.
#[test]
fn a_split_view_divider_collapses_from_the_pointer_not_from_its_limit() {
    let press = Press { place: [200.0, 0.0], size: [1.0, 300.0], parent: [401.0, 300.0], pointer: [200.0, 10.0] };
    let limit = || within_padded(Area::Parent, Padding { start: 120.0, end: 100.0, ..Default::default() });
    let collapse = |measure| stops_with([0.0], StopsOptions { distance: Some(60.0), measure });
    let at = |c: &[Constraint], x: f32| place(c, Grab::WherePressed, &press, [x - 200.0, 0.0])[0];
    let c = [axis(Axis::X), limit(), collapse(Measure::Pointer)];
    let xs = [500.0, 250.0, 100.0, 61.0, 60.0, -40.0, -400.0].map(|x| at(&c, x));
    assert_eq!(xs, [300.0, 250.0, 120.0, 120.0, 0.0, 0.0, 0.0]);
    // Measured from the place the limit gave, the stop is never near enough.
    assert_eq!(at(&[axis(Axis::X), limit(), collapse(Measure::Placed)], 0.0), 120.0);
    // Written before the limit, the limit undoes it.
    assert_eq!(at(&[axis(Axis::X), collapse(Measure::Pointer), limit()], 0.0), 120.0);
}

/// A column that starts at 33.5 and is 80 to 200 pt wide, in whole points.
#[test]
fn a_column_keeps_whole_widths_between_its_limits() {
    let press = Press { place: [133.5, 0.0], size: [7.0, 28.0], parent: [600.0, 28.0], pointer: [137.0, 10.0] };
    let c = [axis(Axis::X), step_from(1.0, 33.5), within(limits([Some(113.5), Some(233.5)], [None, None]))];
    let widths = [0.0, 10.4, 10.6, -300.0, 300.0].map(|dx| place(&c, Grab::WherePressed, &press, [dx, 0.0])[0] - 33.5);
    assert_eq!(widths, [100.0, 110.0, 111.0, 80.0, 200.0]);
}

// The wire.

#[test]
fn decodes_every_constraint() {
    let list: Vec<Constraint> = serde_json::from_value(json!([
        {"kind": "axis", "axis": "x"},
        {"kind": "step", "size": "2.5%"},
        {"kind": "step", "size": 5, "from": 1.5},
        {"kind": "stops", "places": [0, "50%"]},
        {"kind": "stops", "places": [0], "distance": 60, "measure": "pointer"},
        {"kind": "within", "area": "parent"},
        {"kind": "within", "area": "parent", "padding": {"start": 120}},
        {"kind": "within", "area": {"y": [28, null]}},
    ]))
    .unwrap();
    assert_eq!(list, [
        axis(Axis::X),
        step(Length::Percent(2.5)),
        step_from(5.0, 1.5),
        stops([Length::Points(0.0), Length::Percent(50.0)]),
        stops_with([0.0], StopsOptions { distance: Some(60.0), measure: Measure::Pointer }),
        within(Area::Parent),
        within_padded(Area::Parent, Padding { start: 120.0, ..Default::default() }),
        within(limits([None, None], [Some(28.0), None])),
    ]);
}

#[test]
fn refuses_what_it_does_not_know() {
    for wrong in [
        json!({"kind": "spin"}),
        json!({"kind": "axis", "axis": "z"}),
        json!({"kind": "step", "size": "wide"}),
        json!({"kind": "step", "size": "NaN%"}),
        json!({"kind": "within", "area": "somewhere"}),
    ] {
        assert!(serde_json::from_value::<Constraint>(wrong.clone()).is_err(), "{wrong}");
    }
}

// What an element declares.

#[test]
fn a_press_above_or_below_an_element_that_only_moves_along_x_holds_it_where_it_was_taken() {
    let c = [axis(Axis::X), within(Area::Parent)];
    let above = Press { pointer: [130.0, 5.0], ..PRESS };
    assert_eq!(place(&c, Grab::Center, &above, [0.0, 0.0]), [100.0, 50.0]);
    // Beside it along x: its center goes to the pointer. Free on both axes: above is beside it.
    let beside = Press { pointer: [300.0, 5.0], ..PRESS };
    assert_eq!(place(&c, Grab::Center, &beside, [0.0, 0.0]), [280.0, 50.0]);
    assert_eq!(place(&[], Grab::Center, &above, [0.0, 0.0]), [110.0, -5.0]);
}

#[test]
fn what_it_drives_is_the_value_at_rest_and_the_distance_ahead() {
    let drives = Some(Drives { name: "width".into(), at: 80.0 });
    let along = |constraints| Draggable { constraints, drives: drives.clone(), ..Default::default() };
    assert_eq!(along(vec![]).driven([5.0, 7.0]), Some(("width", 85.0)));
    assert_eq!(along(vec![axis(Axis::Y)]).driven([5.0, 7.0]), Some(("width", 87.0)));
    assert_eq!(Draggable::default().driven([5.0, 7.0]), None);
}

#[test]
fn the_backend_is_told_when_a_declaration_is_given_changed_or_taken_away() {
    let mut t = Tree::default();
    let mut effects = |ops: &str| {
        for op in decode_batch(&format!(r#"{{"ops": {ops}}}"#)).unwrap().ops {
            t.apply(op).unwrap();
        }
        let told = t.take_effects().contains(&Effect::Draggable(1));
        (told, t.nodes.get(&1).and_then(|n| n.props.draggable.clone()))
    };
    let slider = r#"{"grab":"center","constraints":[{"kind":"axis","axis":"x"}],"drives":{"name":"ahead","at":0}}"#;
    let (told, declared) = effects(&format!(r#"[["c",1,"view",{{"draggable":{slider},"handle_of":1}}],["a",0,1,0]]"#));
    let want = Draggable { grab: Grab::Center, constraints: vec![axis(Axis::X)], drives: Some(Drives { name: "ahead".into(), at: 0.0 }) };
    assert_eq!((told, declared), (true, Some(want)));
    assert!(!effects(r#"[["u",1,{"label":"Volume"}]]"#).0, "nothing of the drag changed");
    assert_eq!(effects(r#"[["u",1,{"draggable":{}}]]"#), (true, Some(Draggable::default())));
    assert_eq!(effects(r#"[["u",1,{"draggable":null}]]"#), (true, None));
}

// Right to left.

#[test]
fn places_count_from_the_right_edge_when_the_parent_reads_right_to_left() {
    // The parent is at (10, 20); the element is drawn 100 pt from its left edge.
    let (element, parent, pointer) = ([110.0, 70.0, 40.0, 20.0], [10.0, 20.0, 400.0, 300.0], [130.0, 80.0]);
    assert_eq!(Press::from_drawn(element, parent, pointer, false), PRESS);
    let press = Press::from_drawn(element, parent, pointer, true);
    assert_eq!((press.place, press.pointer), ([260.0, 50.0], [280.0, 60.0]));
    // The pointer goes 240 pt to the right, toward the start edge: the stop 10 pt from it.
    let travel = toward_end([240.0, 5.0], true);
    assert_eq!(travel, [-240.0, 5.0]);
    assert_eq!(place(&[axis(Axis::X), stops([10.0, 300.0])], Grab::WherePressed, &press, travel), [10.0, 50.0]);
}

// The app answers late.

/// An app that places the element `delay` frames after it was told, and what a frame draws.
struct App {
    delay: usize,
    /// What it does with the place it is given.
    answer: fn([f32; 2]) -> [f32; 2],
    place: [f32; 2],
    /// (frame it is answered in, input, its place).
    told: Vec<(usize, u64, [f32; 2])>,
}

impl App {
    fn new(delay: usize, answer: fn([f32; 2]) -> [f32; 2]) -> App {
        App { delay, answer, place: PRESS.place, told: Vec::new() }
    }

    fn tell(&mut self, frame: usize, n: u64, placed: [f32; 2]) {
        self.told.push((frame + self.delay, n, placed));
    }

    /// The batches that arrive by this frame are applied; `merges`: as one, naming the latest.
    fn apply(&mut self, frame: usize, merges: bool, d: &mut Dragging) {
        let due = self.told.iter().filter(|(at, ..)| *at <= frame).count();
        for (_, n, placed) in self.told.drain(..due).skip(if merges { due.saturating_sub(1) } else { 0 }) {
            self.place = (self.answer)(placed);
            d.answered(n);
        }
    }

    fn drawn(&self, d: &Dragging) -> [f32; 2] {
        [self.place[0] + d.offset()[0], self.place[1] + d.offset()[1]]
    }
}

fn is_near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3
}

#[test]
fn an_app_that_agrees_is_never_seen_answering() {
    let c = [axis(Axis::X), step_from(3.0, 100.0), within(Area::Parent)];
    for delay in 0..9 {
        for merges in [false, true] {
            let (mut d, mut app) = (Dragging::default(), App::new(delay, |p| p));
            let mut last = PRESS.place;
            for frame in 0..80 {
                let n = frame as u64 + 1;
                let travel = [7.0 * frame as f32, 0.0];
                let given = match frame {
                    0 => Some(d.press(n, &c, Grab::WherePressed, PRESS)),
                    1..40 => d.travel(n, &c, travel),
                    40 => d.release(n, &c, travel),
                    _ => None,
                };
                if let Some(p) = given {
                    app.tell(frame, n, p);
                }
                app.apply(frame, merges, &mut d);
                let now = given.unwrap_or(last);
                // At the pointer in the frame of the input, and it stays there as answers come.
                assert!(is_near(app.drawn(&d), now), "delay {delay}, frame {frame}: {:?}, not {now:?}", app.drawn(&d));
                assert!(now[0] >= last[0], "delay {delay}, frame {frame}: back from {last:?} to {now:?}");
                last = now;
            }
            assert_eq!((app.place, d.offset(), d.is_held()), ([360.0, 50.0], [0.0, 0.0], false));
        }
    }
}

/// The app keeps the element below 100 and the declaration does not say so.
#[test]
fn it_ends_where_an_app_that_disagrees_puts_it() {
    let (mut d, mut app) = (Dragging::default(), App::new(4, |p| [p[0], p[1].max(100.0)]));
    let start = Press { place: [100.0, 150.0], pointer: [120.0, 160.0], ..PRESS };
    app.place = start.place;
    let mut last = start.place;
    for frame in 0..40 {
        let n = frame as u64 + 1;
        let travel = [5.0 * frame as f32, -6.0 * frame as f32];
        let given = match frame {
            0 => Some(d.press(n, &[], Grab::WherePressed, start)),
            1..20 => d.travel(n, &[], travel),
            20 => d.release(n, &[], travel),
            _ => None,
        };
        if let Some(p) = given {
            app.tell(frame, n, p);
        }
        app.apply(frame, false, &mut d);
        let drawn = app.drawn(&d);
        // Along x they agree: it never goes back. Along y it is past the app's limit by no more
        // than the travel not answered yet, four inputs of 6 pt.
        assert!(drawn[0] >= last[0] - 1e-3, "frame {frame}: {last:?}, {drawn:?}");
        assert!(drawn[1] >= 100.0 - 24.0 - 1e-3, "frame {frame}: {drawn:?}");
        last = drawn;
    }
    assert_eq!((app.place, d.offset()), ([200.0, 100.0], [0.0, 0.0]));
}

#[test]
fn a_cancel_goes_back_to_the_press() {
    let (mut d, mut app) = (Dragging::default(), App::new(0, |p| p));
    d.press(1, &[], Grab::Center, Press { pointer: [300.0, 200.0], ..PRESS });
    d.travel(2, &[], [30.0, 30.0]);
    assert_eq!(d.cancel(3), Some(PRESS.place));
    // Before the app has answered anything, and once it has.
    assert_eq!(app.drawn(&d), PRESS.place);
    app.tell(0, 3, PRESS.place);
    app.apply(0, false, &mut d);
    assert_eq!((app.drawn(&d), d.offset(), d.is_held()), (PRESS.place, [0.0, 0.0], false));
}

#[test]
fn a_press_before_the_release_is_answered_goes_on_from_where_it_is_drawn() {
    let (mut d, mut app) = (Dragging::default(), App::new(3, |p| p));
    let first = d.press(1, &[], Grab::WherePressed, PRESS);
    let released = d.release(2, &[], [50.0, 0.0]).unwrap();
    app.tell(0, 1, first);
    app.tell(0, 2, released);
    // The app's layout still has the element at its first place.
    let again = d.press(3, &[], Grab::WherePressed, PRESS);
    app.tell(1, 3, again);
    assert_eq!((again, app.drawn(&d)), ([150.0, 50.0], [150.0, 50.0]));
    let moved = d.travel(4, &[], [10.0, 0.0]).unwrap();
    app.tell(2, 4, moved);
    for frame in 2..8 {
        app.apply(frame, false, &mut d);
        assert!(is_near(app.drawn(&d), [160.0, 50.0]), "frame {frame}: {:?}", app.drawn(&d));
    }
    assert_eq!((app.place, d.offset()), ([160.0, 50.0], [0.0, 0.0]));
}

#[test]
fn an_app_stuck_for_long_is_still_answered_exactly() {
    let mut d = Dragging::default();
    d.press(1, &[], Grab::WherePressed, PRESS);
    for n in 2..=5000 {
        d.travel(n, &[], [n as f32 / 10.0, 0.0]);
    }
    // It answers an early input: the place that input was given is still known.
    d.answered(100);
    assert_eq!(d.offset(), [490.0, 0.0]);
    d.answered(5000);
    assert_eq!(d.offset(), [0.0, 0.0]);
}

#[test]
fn an_input_with_nothing_held_gives_no_place() {
    let mut d = Dragging::default();
    assert_eq!((d.travel(1, &[], [5.0, 5.0]), d.release(2, &[], [5.0, 5.0]), d.cancel(3)), (None, None, None));
    assert_eq!(d.offset(), [0.0, 0.0]);
}
