//! What fingers are doing, as they come and go.

mod common;

use common::*;
use rouge_touchpad_pad::{Button, Description, Event, Hold, Pad, Pinch, SecondaryClick, Settings, Swipe, What};
use rouge_touchpad_trace::synth::{self, Finger, Step};

/// A finger that goes 20 mm down the pad from `x`, down from `from` to `to`.
fn down(x: f64, from: u64, to: u64) -> Finger {
    Finger::line((x, 10.0), (0.0, 20.0), from, to)
}

fn still(x: f64, from: u64, to: u64) -> Finger {
    Finger::line((x, 30.0), (0.0, 0.0), from, to)
}

/// Each movement of the pointer: its even time.
fn pointed(events: &[Event]) -> Vec<u64> {
    events.iter().filter(|e| matches!(e.what, What::Motion { .. })).map(|e| e.even).collect()
}

fn lifted(events: &[Event]) -> u64 {
    events.iter().find(|e| matches!(e.what, What::ScrollLifted { .. })).unwrap().even
}

#[test]
fn a_finger_left_over_after_a_scroll_points_after_a_short_rest() {
    // The second lifts; the first goes on.
    let events = hand(vec![down(40.0, 0, 600), down(60.0, 0, 200)]);
    assert_eq!(story(&events), ["touched", "scroll", "lifted", "motion"]);
    let rest = pointed(&events)[0] - lifted(&events);
    assert!((100_000..=130_000).contains(&rest), "{rest}");
    // From where it was then: 33 mm a second for the 290 ms left, not all since the lift.
    let far = length(sum(motions(&events).into_iter().map(|m| m.1)));
    assert!((8.5..10.0).contains(&far), "{far}");
    // It goes on only within the rest, as when two lift unevenly: nothing.
    let events = hand(vec![Finger { through: vec![(0, (40.0, 10.0)), (280, (40.0, 28.0)), (600, (40.0, 28.0))] }, down(60.0, 0, 200)]);
    assert_eq!(story(&events), ["touched", "scroll", "lifted"]);
    // Still for long, then moving: no hold is told of it.
    let events = hand(vec![Finger { through: vec![(0, (40.0, 10.0)), (200, (40.0, 20.0)), (800, (40.0, 20.0)), (1000, (40.0, 40.0))] }, down(60.0, 0, 200)]);
    assert_eq!(story(&events), ["touched", "scroll", "lifted", "motion"]);
    // A second comes again: they scroll.
    let events = hand(vec![down(40.0, 0, 600), down(60.0, 0, 200), down(70.0, 280, 600)]);
    assert_eq!(story(&events), ["touched", "scroll", "lifted", "scroll", "lifted"]);
}

#[test]
fn two_fingers_left_over_stay_so() {
    let events = hand(vec![down(30.0, 0, 600), down(45.0, 0, 600), down(60.0, 0, 200)]);
    assert_eq!(story(&events), ["touched", "swipe 3", "swiping", "swipe end"]);
    // Until one of them lifts too, and the last has rested.
    let events = hand(vec![down(30.0, 0, 700), down(45.0, 0, 400), down(60.0, 0, 200)]);
    assert_eq!(story(&events), ["touched", "swipe 3", "swiping", "swipe end", "motion"]);
    assert!(pointed(&events)[0] >= 1_000_000 + 500_000);
}

#[test]
fn a_finger_that_lands_late_cancels_the_scroll_before_the_swipe() {
    // Moving as they land, 100 mm a second.
    let moving = |x: f64, from: u64| Finger { through: vec![(from, (x, 10.0 + from as f64 / 10.0)), (400, (x, 50.0))] };
    for gap in [20, 40, 80] {
        let events = hand(vec![moving(30.0, 0), moving(45.0, gap), moving(60.0, 2 * gap)]);
        let told = story(&events);
        let swipe = told.iter().position(|s| s == "swipe 3").unwrap_or_else(|| panic!("{gap}: {told:?}"));
        assert_eq!(&told[swipe - 2..swipe], ["scroll", "scroll cancelled"], "{gap}: {told:?}");
        assert_eq!(&told[swipe..], ["swipe 3", "swiping", "swipe end"], "{gap}");
        assert!(!told.iter().any(|s| s == "lifted"), "{gap}: {told:?}");
    }
}

#[test]
fn a_second_finger_turns_the_pointer_into_a_scroll() {
    let events = hand(vec![down(40.0, 0, 400), Finger::line((60.0, 20.0), (0.0, 10.0), 200, 400)]);
    assert_eq!(story(&events), ["touched", "motion", "scroll", "lifted"]);
    // Fingers that come one just after another scroll at once, and move no pointer.
    let late = |x: f64, from: u64| Finger { through: vec![(from, (x, 10.0)), (50, (x, 10.0)), (300, (x, 30.0))] };
    let events = hand(vec![late(40.0, 0), late(60.0, 30)]);
    assert_eq!(story(&events), ["touched", "scroll", "lifted"]);
}

#[test]
fn three_and_four_fingers_swipe() {
    let events = hand(vec![down(30.0, 0, 300), down(45.0, 10, 300), down(60.0, 20, 300)]);
    assert_eq!(story(&events), ["touched", "swipe 3", "swiping", "swipe end"]);
    let events = hand(vec![down(30.0, 0, 300), down(45.0, 0, 300), down(60.0, 0, 300), down(75.0, 0, 300)]);
    assert_eq!(story(&events), ["touched", "swipe 4", "swiping", "swipe end"]);
    // A fourth lands: the swipe of three is cancelled. One lifts: the swipe is
    // over, and the three left do nothing.
    let events = hand(vec![down(30.0, 0, 400), down(45.0, 0, 400), down(60.0, 0, 400), down(75.0, 150, 300)]);
    assert_eq!(story(&events), ["touched", "swipe 3", "swiping", "swipe cancelled", "swipe 4", "swiping", "swipe end"]);
    // Up and down alike, and not turned about by natural scrolling.
    let first = events.iter().find_map(|e| if let What::Swipe(Swipe::Update { mm }) = e.what { Some(mm) } else { None }).unwrap();
    assert!(first[1] > 0.0);
    let five: Vec<Finger> = (0..5).map(|i| down(20.0 + 14.0 * f64::from(i), 0, 300)).collect();
    assert_eq!(story(&hand(five)), ["touched"]);
}

#[test]
fn a_pad_with_fewer_slots_than_fingers() {
    let pad = synth::Pad { slots: 2, ..synth::Pad::invented() };
    let events = play(&trace(&pad, &[Step::Hand { fingers: vec![down(30.0, 0, 300), down(45.0, 0, 300), down(60.0, 0, 300)] }]));
    assert_eq!(story(&events), ["touched", "swipe 3", "swiping", "swipe end"]);
    let pad = synth::Pad { slots: 1, ..synth::Pad::invented() };
    let events = play(&trace(&pad, &[Step::Hand { fingers: vec![down(40.0, 0, 300), down(60.0, 0, 300)] }]));
    assert_eq!(story(&events), ["touched", "scroll", "lifted"]);
}

#[test]
fn two_fingers_that_part_pinch() {
    let apart = |x: f64, by: f64| Finger::line((x, 30.0), (by, 0.0), 0, 300);
    let events = hand(vec![apart(40.0, -10.0), apart(60.0, 10.0)]);
    assert_eq!(story(&events), ["touched", "pinch", "pinching", "pinch end"]);
    let scales: Vec<f64> = events.iter().filter_map(|e| if let What::Pinch(Pinch::Update { scale, .. }) = e.what { Some(scale) } else { None }).collect();
    // From 20 mm apart to 40; the few millimeters before it was known a pinch are left out.
    assert!(scales[0] < 1.06 && (1.7..2.0).contains(scales.last().unwrap()), "{scales:?}");
    assert!(scales.windows(2).all(|w| w[1] > w[0]), "{scales:?}");
    // One still, the other drawing away.
    let events = hand(vec![still(40.0, 0, 300), apart(60.0, 12.0)]);
    assert_eq!(story(&events)[..2], ["touched", "pinch"]);
}

#[test]
fn two_fingers_that_go_round_each_other_turn() {
    // A quarter turn clockwise about (50, 30), 12 mm out.
    let round = |sign: f64| Finger {
        through: (0..=20u64)
            .map(|k| {
                let s = k as f64 / 20.0;
                let (c, si) = ((1.0 - s * s) / (1.0 + s * s), 2.0 * s / (1.0 + s * s));
                (k * 20, (50.0 + sign * 12.0 * c, 30.0 + sign * 12.0 * si))
            })
            .collect(),
    };
    let events = hand(vec![round(1.0), round(-1.0)]);
    assert_eq!(story(&events), ["touched", "pinch", "pinching", "pinch end"]);
    let turned: f64 = events.iter().filter_map(|e| if let What::Pinch(Pinch::Update { rotation, .. }) = e.what { Some(rotation) } else { None }).sum();
    assert!((75.0..=90.0).contains(&turned), "{turned}");
}

#[test]
fn fingers_that_rest_are_a_hold_and_a_touch_is_said_at_once() {
    for fingers in 1..=4 {
        let events = play(&invented(&[Step::Rest { fingers, at: (50.0, 30.0), ms: 500 }, Step::Wait { ms: 100 }]));
        assert_eq!(story(&events), ["touched".to_owned(), format!("hold {fingers}"), "hold end".to_owned()]);
        assert_eq!((events[0].t, events[1].t), (1_000_000, 1_180_000));
    }
    // Less than a hold's time: nothing but the touch (a tap is T3197's).
    assert_eq!(story(&play(&invented(&[Step::Tap { fingers: 2, at: (50.0, 30.0), ms: 100 }]))), ["touched"]);
    // A hold that then moves.
    let moved = |x: f64| Finger { through: vec![(0, (x, 40.0)), (300, (x, 40.0)), (500, (x, 20.0))] };
    assert_eq!(story(&hand(vec![moved(40.0), moved(60.0)])), ["touched", "hold 2", "hold cancelled", "scroll", "lifted"]);
    // Another finger comes onto a hold, and one lifts from it.
    let events = hand(vec![still(40.0, 0, 800), still(60.0, 300, 800)]);
    assert_eq!(story(&events), ["touched", "hold 1", "hold cancelled", "hold 2", "hold end"]);
    let events = hand(vec![still(40.0, 0, 800), still(60.0, 0, 300)]);
    assert_eq!(story(&events), ["touched", "hold 2", "hold end", "hold 1", "hold end"]);
}

#[test]
fn the_button_passes_through_and_a_press_can_drag() {
    let events = play(&invented(&[Step::Click { at: (50.0, 30.0), ms: 500 }]));
    assert_eq!(story(&events), ["touched", "down", "up"]);
    assert!(events.iter().any(|e| e.what == What::Button { which: Button::Left, is_down: true }));
    let t = invented(&[Step::Stroke { fingers: 1, at: (20.0, 30.0), by: (40.0, 0.0), ms: 300 }]);
    let mut all = frames(&t);
    for f in &mut all[..20] {
        f.btn = vec![Button::Left];
    }
    assert_eq!(story(&play_frames(&t, &all, Settings::default())), ["touched", "down", "motion", "up", "motion"]);
}

#[test]
fn an_end_ends_all_and_the_next_touch_is_new() {
    // With the button down from the first frame, any number of fingers drag.
    let cases: [(u32, &[&str]); 4] = [
        (1, &["touched", "down", "motion", "up"]),
        (2, &["touched", "down", "motion", "up"]),
        (3, &["touched", "down", "motion", "up"]),
        (0, &[]),
    ];
    for (fingers, want) in cases {
        let t = invented(&[Step::Stroke { fingers: fingers.max(1), at: (40.0, 20.0), by: (10.0, 10.0), ms: 200 }]);
        let mut pad = Pad::new(&Description { header: t.header.clone(), is_built_in: false }, Settings::default());
        let mut out: Vec<Event> = Vec::new();
        for mut f in frames(&t).into_iter().take(if fingers == 0 { 0 } else { 10 }) {
            f.btn = vec![Button::Left];
            pad.frame(&f, &mut out);
        }
        pad.end(2_000_000, &mut out);
        assert_eq!(story(&out), want);
        assert_eq!(pad.wake_at(), None);
        out.clear();
        pad.end(2_000_000, &mut out);
        assert!(out.is_empty(), "{out:?}");
        pad.frame(&frames(&t)[0], &mut out);
        assert_eq!(story(&out), ["touched"]);
    }
}

#[test]
fn a_hold_with_no_frames_comes_by_the_tick() {
    let t = invented(&[Step::Rest { fingers: 2, at: (50.0, 30.0), ms: 500 }]);
    let mut pad = Pad::new(&Description { header: t.header.clone(), is_built_in: true }, Settings::default());
    let mut out = Vec::new();
    pad.frame(&frames(&t)[0], &mut out);
    assert_eq!(pad.wake_at(), Some(1_180_000));
    pad.tick(1_179_999, &mut out);
    assert_eq!(out.len(), 1);
    pad.tick(1_250_000, &mut out);
    assert_eq!(out[1], Event { t: 1_180_000, even: 1_180_000, what: What::Hold(Hold::Begin { fingers: 2 }) });
    assert_eq!(pad.wake_at(), None);
}

/// A click by `fingers` side by side at `at`: the pad pressed once they are
/// down, let go before they lift.
fn click(fingers: u32, at: (f64, f64), settings: Settings) -> Vec<Event> {
    let t = invented(&[Step::Rest { fingers, at, ms: 300 }]);
    let mut all = frames(&t);
    for f in &mut all[5..15] {
        f.btn = vec![Button::Left];
    }
    play_frames(&t, &all, settings)
}

fn buttons(events: &[Event]) -> Vec<(Button, bool)> {
    events.iter().filter_map(|e| if let What::Button { which, is_down } = e.what { Some((which, is_down)) } else { None }).collect()
}

#[test]
fn which_button_by_the_fingers_or_by_the_corner() {
    use Button::{Left, Middle, Right};
    let set = |secondary_click| Settings { secondary_click, ..Settings::default() };
    for (fingers, want) in [(1, Left), (2, Right), (3, Middle), (4, Left)] {
        assert_eq!(buttons(&click(fingers, (50.0, 30.0), set(SecondaryClick::TwoFingers))), [(want, true), (want, false)], "{fingers}");
    }
    // The invented pad is 100 by 60 mm: a corner is 40 wide and 15 high.
    for (method, at, want) in [
        (SecondaryClick::BottomRight, (80.0, 52.0), Right),
        (SecondaryClick::BottomRight, (55.0, 52.0), Left),
        (SecondaryClick::BottomRight, (80.0, 40.0), Left),
        (SecondaryClick::BottomRight, (20.0, 52.0), Left),
        (SecondaryClick::BottomLeft, (20.0, 52.0), Right),
        (SecondaryClick::BottomLeft, (80.0, 52.0), Left),
    ] {
        assert_eq!(buttons(&click(1, at, set(method))), [(want, true), (want, false)], "{method:?} {at:?}");
    }
    // Two fingers away from the corner are no secondary click then.
    assert_eq!(buttons(&click(2, (50.0, 30.0), set(SecondaryClick::BottomRight))), [(Left, true), (Left, false)]);
}

#[test]
fn a_pad_with_its_own_buttons_passes_them() {
    let mut t = invented(&[Step::Rest { fingers: 2, at: (50.0, 30.0), ms: 300 }]);
    t.header.buttons = vec![Button::Left, Button::Right, Button::Middle];
    t.header.props = vec![];
    let mut all = frames(&t);
    for (i, f) in all.iter_mut().enumerate().take(20).skip(5) {
        f.btn = if i < 10 { vec![Button::Left] } else if i < 15 { vec![Button::Left, Button::Right] } else { vec![Button::Middle] };
    }
    use Button::{Left, Middle, Right};
    let want = [(Left, true), (Right, true), (Left, false), (Right, false), (Middle, true), (Middle, false)];
    assert_eq!(buttons(&play_frames(&t, &all, Settings::default())), want);
}

#[test]
fn a_pressed_pad_drags_by_the_finger_that_moves_and_never_scrolls_or_pinches() {
    // A thumb that presses and stays, and a finger that moves: up, sideways,
    // away from the thumb.
    for by in [(0.0, -20.0), (20.0, 0.0), (20.0, -20.0)] {
        let t = invented(&[Step::Hand { fingers: vec![still(30.0, 0, 600), Finger::line((55.0, 30.0), by, 0, 600)] }]);
        let mut all = frames(&t);
        for f in &mut all[3..55] {
            f.btn = vec![Button::Left];
        }
        let events = play_frames(&t, &all, Settings::default());
        let told = story(&events);
        assert_eq!(told[..3], ["touched", "down", "motion"], "{by:?} {told:?}");
        assert!(!told.iter().any(|s| s == "scroll" || s == "pinch"), "{by:?} {told:?}");
        // About what the moving finger went while pressed, not the mean of the two.
        let went = length(sum(motions(&events).into_iter().map(|m| m.1)));
        let whole = f64::hypot(by.0, by.1) * 52.0 / 60.0;
        assert!((went - whole).abs() < 1.5, "{by:?}: {went} {whole}");
    }
}

#[test]
fn a_click_stays_where_it_was_aimed() {
    // The tip rolls a millimeter as it presses and as it lets go.
    let t = invented(&[Step::Hand {
        fingers: vec![Finger { through: vec![(0, (50.0, 30.0)), (100, (50.0, 30.0)), (140, (50.0, 31.0)), (300, (50.0, 31.0)), (340, (50.0, 30.0)), (500, (50.0, 30.0))] }],
    }]);
    let mut all = frames(&t);
    for f in &mut all[10..32] {
        f.btn = vec![Button::Left];
    }
    assert_eq!(story(&play_frames(&t, &all, Settings::default())), ["touched", "down", "up"]);
}
