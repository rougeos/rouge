//! Typing and a shut lid keep a built-in pad still. The traces start at one
//! second.

mod common;

use common::*;
use rouge_touchpad_pad::{Button, Description, Event, Fact, Pad, Settings, What};
use rouge_touchpad_trace::synth::{Finger, Step};

const KEY: Fact = Fact::Key { is_typing: true };
const OTHER: Fact = Fact::Key { is_typing: false };

fn played(fingers: Vec<Finger>, facts: &[(u64, Fact)]) -> Vec<Event> {
    let t = invented(&[Step::Hand { fingers }]);
    play_with(&t, &frames(&t), Settings::default(), facts)
}

fn go(from: u64, to: u64) -> Finger {
    Finger::line((30.0, 30.0), (40.0, 0.0), from, to)
}

fn tapping(from: u64) -> Finger {
    Finger::line((50.0, 30.0), (0.0, 0.0), from, from + 80)
}

fn gone(events: &[Event]) -> f64 {
    length(sum(motions(events).into_iter().map(|m| m.1)))
}

#[test]
fn just_after_a_key_the_pad_does_nothing() {
    // A stroke and a tap that begin 100 ms after it.
    assert!(played(vec![go(100, 280)], &[(1_000_000, KEY)]).is_empty());
    assert!(played(vec![tapping(100)], &[(1_000_000, KEY)]).is_empty());
    // One that lies on, moving a little, when the typing is over.
    let palm = Finger { through: vec![(100, (40.0, 30.0)), (600, (41.0, 31.0)), (900, (42.0, 31.0))] };
    assert!(played(vec![palm], &[(1_000_000, KEY)]).is_empty());
}

#[test]
fn a_stroke_begun_after_it_works_at_once() {
    let events = played(vec![go(400, 700)], &[(1_000_000, KEY)]);
    assert_eq!(story(&events), ["touched", "motion"]);
    assert!(events[1].t <= 1_430_000 + 20_000, "{}", events[1].t);
    assert!((gone(&events) - 40.0).abs() < 0.2);
    // And a tap.
    assert_eq!(story(&played(vec![tapping(400)], &[(1_000_000, KEY)])), ["touched", "down", "up"]);
}

#[test]
fn a_finger_begun_while_typing_comes_back_once_it_moves() {
    // Down 200 ms after the key, moving only when the typing is over.
    let late = Finger { through: vec![(200, (30.0, 30.0)), (500, (30.0, 30.0)), (800, (60.0, 30.0))] };
    let events = played(vec![late], &[(1_000_000, KEY)]);
    assert_eq!(story(&events), ["touched", "motion"]);
    assert!((20.0..26.0).contains(&gone(&events)), "{}", gone(&events));
}

#[test]
fn a_finger_already_moving_is_not_cut_off() {
    let events = played(vec![go(0, 600)], &[(1_300_000, KEY)]);
    assert_eq!(story(&events), ["touched", "motion"]);
    assert!((gone(&events) - 40.0).abs() < 0.2);
    let two = |x: f64| Finger::line((x, 10.0), (0.0, 30.0), 0, 600);
    assert_eq!(story(&played(vec![two(40.0), two(60.0)], &[(1_300_000, KEY)])), ["touched", "scroll", "lifted"]);
    // One that rests is held back: it moves nothing while the typing lasts.
    let waits = Finger { through: vec![(0, (30.0, 30.0)), (300, (30.0, 30.0)), (480, (60.0, 30.0))] };
    assert_eq!(story(&played(vec![waits], &[(1_100_000, KEY)])), ["touched"]);
    // And its touch is no tap.
    let rests = Finger::line((50.0, 30.0), (0.0, 0.0), 0, 150);
    assert_eq!(story(&played(vec![rests], &[(1_050_000, KEY)])), ["touched"]);
}

#[test]
fn keys_of_a_shortcut_leave_the_pad_alone() {
    assert_eq!(story(&played(vec![go(100, 400)], &[(1_000_000, OTHER)])), ["touched", "motion"]);
    // And so do all keys when the setting is off, and on a pad of its own.
    let t = invented(&[Step::Hand { fingers: vec![tapping(100)] }]);
    let off = Settings { disable_while_typing: false, ..Settings::default() };
    assert_eq!(story(&play_with(&t, &frames(&t), off, &[(1_000_000, KEY)])), ["touched", "down", "up"]);
    let mut pad = Pad::new(&Description { header: t.header.clone(), is_built_in: false }, Settings::default());
    let mut out = Vec::new();
    pad.fact(KEY, 1_000_000, &mut out);
    pad.fact(Fact::Lid(true), 1_000_000, &mut out);
    frames(&t).iter().for_each(|f| pad.frame(f, &mut out));
    assert_eq!(story(&out), ["touched", "down", "up"]);
}

#[test]
fn a_press_counts_and_a_drag_goes_on() {
    let t = invented(&[Step::Click { at: (50.0, 30.0), ms: 100 }]);
    let events = play_with(&t, &frames(&t), Settings::default(), &[(1_000_000, KEY)]);
    assert_eq!(story(&events), ["touched", "down", "up"]);
    let t = invented(&[Step::Hand { fingers: vec![go(0, 600)] }]);
    let mut all = frames(&t);
    all.iter_mut().take(55).skip(2).for_each(|f| f.btn = vec![Button::Left]);
    let events = play_with(&t, &all, Settings::default(), &[(1_100_000, KEY)]);
    assert!((gone(&events) - 40.0).abs() < 6.0 && story(&events)[..3] == ["touched", "down", "motion"], "{}", gone(&events));
}

#[test]
fn a_palm_left_from_typing_makes_no_click_secondary() {
    // It landed as a key was pressed; a finger comes later and presses.
    let palm = Finger::line((30.0, 40.0), (0.0, 0.0), 0, 900);
    let finger = Finger::line((60.0, 20.0), (0.0, 0.0), 600, 900);
    let t = invented(&[Step::Hand { fingers: vec![palm, finger] }]);
    let mut all = frames(&t);
    all.iter_mut().skip(70).take(10).for_each(|f| f.btn = vec![Button::Left]);
    let events = play_with(&t, &all, Settings::default(), &[(1_000_000, KEY)]);
    let which: Vec<Button> = events.iter().filter_map(|e| if let What::Button { which, .. } = e.what { Some(which) } else { None }).collect();
    assert_eq!(which, [Button::Left, Button::Left]);
    // Two that press just after a key are two.
    let two = |x: f64| Finger::line((x, 30.0), (0.0, 0.0), 100, 500);
    let t = invented(&[Step::Hand { fingers: vec![two(40.0), two(60.0)] }]);
    let mut all = frames(&t);
    all.iter_mut().skip(20).take(10).for_each(|f| f.btn = vec![Button::Left]);
    let events = play_with(&t, &all, Settings::default(), &[(1_000_000, KEY)]);
    assert!(events.iter().any(|e| e.what == What::Button { which: Button::Right, is_down: true }), "{:?}", story(&events));
}

#[test]
fn a_key_lets_a_waiting_tap_go() {
    let t = invented(&[Step::Tap { fingers: 1, at: (50.0, 30.0), ms: 80 }, Step::Wait { ms: 500 }]);
    let settings = Settings { tap_and_drag: true, ..Settings::default() };
    let mut pad = Pad::new(&Description { header: t.header.clone(), is_built_in: true }, settings);
    let mut out = Vec::new();
    frames(&t).iter().for_each(|f| pad.frame(f, &mut out));
    pad.fact(KEY, 1_150_000, &mut out);
    assert_eq!(story(&out), ["touched", "down", "up"]);
    assert_eq!(out[2].t, 1_150_000);
}

#[test]
fn a_shut_lid_ends_all_and_keeps_the_pad_still() {
    let two = |x: f64| Finger::line((x, 10.0), (0.0, 40.0), 0, 900);
    let events = played(vec![two(40.0), two(60.0)], &[(1_300_000, Fact::Lid(true))]);
    assert_eq!(story(&events), ["touched", "scroll", "scroll cancelled"]);
    // Opened again: what is on the pad is a new touch.
    let events = played(vec![go(0, 900)], &[(1_300_000, Fact::Lid(true)), (1_600_000, Fact::Lid(false))]);
    assert_eq!(story(&events), ["touched", "motion", "touched", "motion"]);
    assert!(!events.iter().any(|e| (1_310_000..1_600_000).contains(&e.t)));
    // A button held is let go.
    let t = invented(&[Step::Click { at: (50.0, 30.0), ms: 500 }]);
    let events = play_with(&t, &frames(&t), Settings::default(), &[(1_200_000, Fact::Lid(true))]);
    assert_eq!(story(&events), ["touched", "down", "up"]);
    assert_eq!(events.last().map(|e| (e.t, e.what)), Some((1_200_000, What::Button { which: Button::Left, is_down: false })));
}
