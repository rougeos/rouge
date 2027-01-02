//! Taps, and tap and drag.

mod common;

use common::*;
use rouge_touchpad_pad::{Button, Description, Event, Fact, Pad, Settings, What};
use rouge_touchpad_trace::synth::{Finger, Step};

const MID: (f64, f64) = (50.0, 30.0);

fn tap(fingers: u32, ms: u64) -> Step {
    Step::Tap { fingers, at: MID, ms }
}

fn buttons(events: &[Event]) -> Vec<(Button, bool)> {
    events.iter().filter_map(|e| if let What::Button { which, is_down } = e.what { Some((which, is_down)) } else { None }).collect()
}

fn click(which: Button) -> [(Button, bool); 2] {
    [(which, true), (which, false)]
}

const LEFT: [(Button, bool); 2] = [(Button::Left, true), (Button::Left, false)];

fn dragging() -> Settings {
    Settings { tap_and_drag: true, ..Settings::default() }
}

fn with(steps: &[Step], settings: Settings) -> Vec<Event> {
    let t = invented(steps);
    play_frames(&t, &frames(&t), settings)
}

#[test]
fn a_tap_by_one_two_or_three_fingers_clicks_at_the_lift() {
    for (fingers, which) in [(1, Button::Left), (2, Button::Right), (3, Button::Middle)] {
        let events = play(&invented(&[tap(fingers, 80)]));
        assert_eq!(story(&events), ["touched", "down", "up"], "{fingers}");
        assert_eq!(buttons(&events), click(which), "{fingers}");
        // At the lift, with no wait: eight reports of 10 ms and one.
        assert_eq!((events[1].t, events[2].t), (1_090_000, 1_090_000));
    }
    assert_eq!(story(&play(&invented(&[tap(4, 80)]))), ["touched"]);
}

#[test]
fn a_long_touch_and_a_setting_off_are_no_tap() {
    assert!(buttons(&play(&invented(&[tap(1, 250)]))).is_empty());
    // A second finger late enough that no rest of the two is a hold yet.
    let at = |x: f64, from: u64| Finger::line((x, 30.0), (0.0, 0.0), from, 250);
    assert!(buttons(&hand(vec![at(40.0, 0), at(58.0, 100)])).is_empty());
    let off = Settings { tap_to_click: false, ..Settings::default() };
    assert!(buttons(&with(&[tap(1, 80)], off)).is_empty());
}

#[test]
fn one_fresh_finger_does_not_wait_for_a_tap() {
    // A millimeter, slowly: the pointer goes from its own 0.3 mm on, as with
    // no tap to wait for.
    let nudge = [Step::Stroke { fingers: 1, at: MID, by: (1.0, 0.0), ms: 400 }];
    let events = play(&invented(&nudge));
    assert_eq!(events, with(&nudge, Settings { tap_to_click: false, ..Settings::default() }));
    assert_eq!(story(&events), ["touched", "motion"]);
    assert!(events[1].t <= 1_160_000, "{}", events[1].t);
}

#[test]
fn a_tap_that_wobbles_still_clicks_and_a_stroke_is_no_tap() {
    let wobble = |x: f64| Finger { through: vec![(0, (x, 30.0)), (40, (x + 0.8, 30.6)), (90, (x + 0.8, 30.6))] };
    // One finger: the pointer goes no farther than the finger wobbled.
    let events = hand(vec![wobble(40.0)]);
    assert_eq!(story(&events), ["touched", "motion", "down", "up"]);
    assert!(length(sum(motions(&events).into_iter().map(|m| m.1))) <= 1.0);
    // Two: nothing scrolls before the click.
    assert_eq!(story(&hand(vec![wobble(40.0), wobble(58.0)])), ["touched", "down", "up"]);
    for fingers in [1, 2] {
        let events = play(&invented(&[Step::Stroke { fingers, at: MID, by: (6.0, 0.0), ms: 100 }]));
        assert!(buttons(&events).is_empty(), "{fingers} {:?}", story(&events));
        assert_eq!(story(&events)[1], ["motion", "scroll"][fingers as usize - 1]);
    }
}

#[test]
fn a_scroll_has_no_tap_in_it() {
    // One finger lifts after a short scroll, and the other just after.
    let go = |x: f64, to: u64| Finger::line((x, 20.0), (0.0, 8.0), 0, to);
    let events = hand(vec![go(40.0, 100), go(60.0, 130)]);
    assert!(buttons(&events).is_empty(), "{:?}", story(&events));
    // A scroll that stops, and both lift within a tap's time.
    let stop = |x: f64| Finger { through: vec![(0, (x, 20.0)), (60, (x, 23.0)), (150, (x, 23.0))] };
    let events = hand(vec![stop(40.0), stop(60.0)]);
    assert_eq!(story(&events), ["touched", "scroll", "lifted"]);
}

#[test]
fn fingers_that_lift_and_land_unevenly_still_tap() {
    let at = |x: f64, from: u64, to: u64| Finger::line((x, 30.0), (0.0, 0.0), from, to);
    let events = hand(vec![at(40.0, 0, 90), at(58.0, 30, 130)]);
    assert_eq!(story(&events), ["touched", "down", "up"]);
    assert_eq!(buttons(&events), click(Button::Right));
}

#[test]
fn a_touch_that_stops_a_glide_is_no_tap() {
    let t = invented(&[tap(1, 80), Step::Wait { ms: 100 }, tap(1, 80)]);
    let mut pad = Pad::new(&Description { header: t.header.clone(), is_built_in: true }, Settings::default());
    let mut out = Vec::new();
    pad.fact(Fact::Glide(true), 900_000, &mut out);
    for f in frames(&t) {
        pad.frame(&f, &mut out);
    }
    // The first only stops it; the second clicks.
    assert_eq!(story(&out), ["touched", "down", "up"]);
    assert!(out.iter().filter(|e| matches!(e.what, What::Button { .. })).all(|e| e.t > 1_200_000));
    // A glide that ended by itself.
    let mut pad = Pad::new(&Description { header: t.header.clone(), is_built_in: true }, Settings::default());
    out.clear();
    pad.fact(Fact::Glide(true), 900_000, &mut out);
    pad.fact(Fact::Glide(false), 950_000, &mut out);
    pad.frame(&frames(&t)[0], &mut out);
    for f in &frames(&t)[1..10] {
        pad.frame(f, &mut out);
    }
    assert_eq!(buttons(&out), LEFT);
}

#[test]
fn with_tap_and_drag_the_release_waits() {
    let events = with(&[tap(1, 80)], dragging());
    assert_eq!(buttons(&events), LEFT);
    assert_eq!((events[1].t, events[2].t), (1_090_000, 1_340_000));
    // Two and three fingers drag nothing, and wait for nothing.
    let events = with(&[tap(2, 80)], dragging());
    assert_eq!(events[1].t, events[2].t);
}

#[test]
fn a_tap_and_a_finger_again_drag_and_two_taps_are_two_clicks() {
    let stroke = Step::Stroke { fingers: 1, at: (30.0, 30.0), by: (30.0, 0.0), ms: 300 };
    let events = with(&[tap(1, 80), Step::Wait { ms: 60 }, stroke.clone()], dragging());
    assert_eq!(story(&events), ["touched", "down", "touched", "motion", "up"]);
    let events = with(&[tap(1, 80), Step::Wait { ms: 60 }, tap(1, 80)], dragging());
    assert_eq!(story(&events), ["touched", "down", "touched", "up", "down", "up"]);
    // The second one waits for nothing.
    assert!(events.iter().rev().take(2).all(|e| e.t == events[events.len() - 1].t), "{events:?}");
    // The finger rests, then moves: still the drag, and no hold.
    let rest = Finger { through: vec![(0, (30.0, 30.0)), (400, (30.0, 30.0)), (600, (50.0, 30.0))] };
    let events = with(&[tap(1, 80), Step::Wait { ms: 60 }, Step::Hand { fingers: vec![rest] }], dragging());
    assert_eq!(story(&events), ["touched", "down", "touched", "motion", "up"]);
    // Too late to be the same.
    let events = with(&[tap(1, 80), Step::Wait { ms: 300 }, stroke], dragging());
    assert_eq!(story(&events), ["touched", "down", "up", "touched", "motion"]);
    // Two fingers come instead.
    let events = with(&[tap(1, 80), Step::Wait { ms: 60 }, tap(2, 80)], dragging());
    assert_eq!(buttons(&events), [click(Button::Left), click(Button::Right)].concat());
    assert_eq!(story(&events), ["touched", "down", "up", "touched", "down", "up"]);
}

#[test]
fn a_press_or_an_end_lets_a_waiting_tap_go() {
    let t = invented(&[tap(1, 80), Step::Wait { ms: 60 }, Step::Click { at: MID, ms: 100 }]);
    let events = play_frames(&t, &frames(&t), dragging());
    assert_eq!(buttons(&events), [LEFT, LEFT].concat());
    let mut pad = Pad::new(&Description { header: t.header.clone(), is_built_in: true }, dragging());
    let mut out = Vec::new();
    for f in &frames(&t)[..10] {
        pad.frame(f, &mut out);
    }
    assert_eq!(pad.wake_at(), Some(1_340_000));
    pad.end(1_100_000, &mut out);
    assert_eq!(buttons(&out), LEFT);
    assert_eq!(pad.wake_at(), None);
    // And so does turning the setting off.
    let mut pad = Pad::new(&Description { header: t.header.clone(), is_built_in: true }, dragging());
    out.clear();
    for f in &frames(&t)[..10] {
        pad.frame(f, &mut out);
    }
    pad.fact(Fact::Settings(Settings::default()), 1_100_000, &mut out);
    assert_eq!(buttons(&out), LEFT);
}
