//! Palms and thumbs: what only touches the pad moves and clicks nothing.
//! The invented pad is 100 by 60 mm, so its side edges are 8 mm wide and its
//! low part is below 45 mm.

mod common;

use common::*;
use rouge_touchpad_pad::{Button, Description, Event, Frame, Pad, Settings, Tool, What};
use rouge_touchpad_trace::{
    Axis, Range, Trace,
    synth::{Finger, Step},
};

/// A finger that rests at (x, y) from `from` to `to` ms.
fn rest(x: f64, y: f64, from: u64, to: u64) -> Finger {
    Finger::line((x, y), (0.0, 0.0), from, to)
}

/// One that moves from `from` to `to` ms.
fn go(at: (f64, f64), by: (f64, f64), from: u64, to: u64) -> Finger {
    Finger::line(at, by, from, to)
}

fn buttons(events: &[Event]) -> Vec<(Button, bool)> {
    events.iter().filter_map(|e| if let What::Button { which, is_down } = e.what { Some((which, is_down)) } else { None }).collect()
}

/// The trace of fingers, each contact changed by `change` (its slot, its frame).
fn changed(fingers: Vec<Finger>, change: impl Fn(&mut Trace, &mut Vec<Frame>)) -> Vec<Event> {
    let mut t = invented(&[Step::Hand { fingers }]);
    let mut all = frames(&t);
    change(&mut t, &mut all);
    play_frames(&t, &all, Settings::default())
}

/// A palm resting at the middle, slot 0, and a finger that points, slot 1.
fn palm_and_finger() -> Vec<Finger> {
    vec![rest(40.0, 30.0, 0, 500), go((60.0, 20.0), (20.0, 0.0), 100, 500)]
}

fn alone(events: &[Event]) {
    assert_eq!(story(events), ["touched", "motion"]);
    let went = length(sum(motions(events).into_iter().map(|m| m.1)));
    assert!((went - 20.0).abs() < 0.5, "{went}");
}

#[test]
fn what_the_pad_calls_a_palm_is_left_out_and_stays_out() {
    let events = changed(palm_and_finger(), |_, all| {
        // Marked at its first frames only.
        all.iter_mut().take(3).flat_map(|f| &mut f.c).filter(|c| c.s == 0).for_each(|c| c.tool = Tool::Palm);
    });
    alone(&events);
    // Marked in the middle of a scroll: it is cancelled, and the other points.
    let events = changed(vec![go((40.0, 10.0), (0.0, 30.0), 0, 600), go((60.0, 10.0), (0.0, 30.0), 0, 600)], |_, all| {
        all.iter_mut().skip(30).flat_map(|f| &mut f.c).filter(|c| c.s == 0).for_each(|c| c.tool = Tool::Palm);
    });
    assert_eq!(story(&events), ["touched", "scroll", "scroll cancelled", "motion"]);
}

#[test]
fn a_contact_as_long_as_a_palm_is_one() {
    let sized = |res: i32| {
        move |t: &mut Trace, all: &mut Vec<Frame>| {
            t.header.axes.touch_major = Some(Axis { min: 0, max: 1000, res });
            // 35 mm and 9 mm, at 10 units a millimeter.
            all.iter_mut().flat_map(|f| &mut f.c).for_each(|c| c.maj = Some(if c.s == 0 { 350 } else { 90 }));
        }
    };
    alone(&changed(palm_and_finger(), sized(10)));
    // A size in no unit says nothing: two contacts, and no pointer alone.
    let events = changed(palm_and_finger(), sized(0));
    assert_ne!(story(&events), ["touched", "motion"]);
}

#[test]
fn a_contact_that_lands_as_heavy_as_a_palm_is_one_and_a_press_is_not() {
    let events = changed(palm_and_finger(), |t, all| {
        t.header.axes.pressure = Some(Range { min: 0, max: 255 });
        all.iter_mut().flat_map(|f| &mut f.c).filter(|c| c.s == 0).for_each(|c| c.p = Some(240));
    });
    alone(&events);
    // Presses hard long after it landed: still a finger, and its tap or click stands.
    let events = changed(vec![rest(40.0, 30.0, 0, 500), rest(58.0, 30.0, 0, 500)], |_, all| {
        all.iter_mut().skip(20).flat_map(|f| &mut f.c).for_each(|c| c.p = Some(250));
        all.iter_mut().skip(25).take(10).for_each(|f| f.btn = vec![Button::Left]);
    });
    assert_eq!(buttons(&events), [(Button::Right, true), (Button::Right, false)]);
}

#[test]
fn a_palm_at_the_side_of_a_built_in_pad_moves_nothing() {
    // It slides a little while a finger points.
    let events = hand(vec![go((3.0, 30.0), (2.0, 2.0), 0, 500), go((60.0, 20.0), (20.0, 0.0), 150, 500)]);
    alone(&events);
    // Alone: no movement, no hold, no tap.
    assert!(hand(vec![go((97.0, 30.0), (-1.0, 3.0), 0, 500)]).is_empty());
    assert!(hand(vec![rest(3.0, 30.0, 0, 80)]).is_empty());
    // On a pad that is not the computer's own, no hand lies there.
    let t = invented(&[Step::Hand { fingers: vec![rest(3.0, 30.0, 0, 80)] }]);
    let mut pad = Pad::new(&Description { header: t.header.clone(), is_built_in: false }, Settings::default());
    let mut out = Vec::new();
    frames(&t).iter().for_each(|f| pad.frame(f, &mut out));
    assert_eq!(story(&out), ["touched", "down", "up"]);
}

#[test]
fn a_finger_that_begins_at_the_side_is_a_finger_once_it_goes_in() {
    let events = hand(vec![go((4.0, 30.0), (30.0, 0.0), 0, 300)]);
    assert_eq!(story(&events), ["touched", "motion"]);
    assert!(length(sum(motions(&events).into_iter().map(|m| m.1))) > 22.0);
    // Two that tap beside each other are two, one at the side.
    let events = hand(vec![rest(4.0, 30.0, 0, 80), rest(24.0, 30.0, 20, 80)]);
    assert_eq!(buttons(&events), [(Button::Right, true), (Button::Right, false)]);
    // Two that scroll, one along the side, together or far apart.
    for other in [24.0, 70.0] {
        let events = hand(vec![go((4.0, 10.0), (0.0, 30.0), 0, 300), go((other, 10.0), (0.0, 30.0), 0, 300)]);
        let told = story(&events);
        assert_eq!(told[told.len() - 2..], ["scroll", "lifted"], "{other} {told:?}");
        assert!(sum(scrolls(&events))[1] < -22.0, "{other}");
    }
}

#[test]
fn a_resting_thumb_takes_no_part() {
    // It rests, then a finger points.
    let events = hand(vec![rest(45.0, 52.0, 0, 900), go((60.0, 20.0), (20.0, 0.0), 500, 900)]);
    let told = story(&events);
    assert_eq!(told[told.len() - 2..], ["touched", "motion"], "{told:?}");
    assert!(!told.iter().any(|s| s == "scroll" || s == "pinch"), "{told:?}");
    // It lands beside a finger that points.
    let events = hand(vec![go((30.0, 20.0), (40.0, 0.0), 0, 600), rest(45.0, 52.0, 200, 600)]);
    assert_eq!(story(&events), ["touched", "motion"]);
    // It rests while two scroll: a scroll.
    let scrolling = |x: f64| go((x, 10.0), (0.0, 25.0), 500, 800);
    let events = hand(vec![rest(45.0, 55.0, 0, 800), scrolling(40.0), scrolling(60.0)]);
    let told = story(&events);
    assert_eq!(told[told.len() - 3..], ["touched", "scroll", "lifted"], "{told:?}");
    assert!((sum(scrolls(&events))[1] + 25.0).abs() < 0.3, "{:?}", sum(scrolls(&events)));
    // And a tap beside it is one finger's.
    let events = hand(vec![rest(45.0, 52.0, 0, 900), rest(60.0, 20.0, 500, 580)]);
    assert_eq!(buttons(&events), [(Button::Left, true), (Button::Left, false)]);
}

#[test]
fn a_thumb_that_presses_clicks_as_one_finger_and_the_other_drags() {
    let events = changed(vec![rest(45.0, 52.0, 0, 900), go((60.0, 20.0), (20.0, 0.0), 500, 900)], |_, all| {
        all.iter_mut().skip(45).take(40).for_each(|f| f.btn = vec![Button::Left]);
    });
    assert_eq!(buttons(&events), [(Button::Left, true), (Button::Left, false)]);
    assert!((length(sum(motions(&events).into_iter().map(|m| m.1))) - 20.0).abs() < 2.0);
    // The thumb comes to press while the finger rests.
    let events = changed(vec![rest(60.0, 20.0, 0, 900), rest(45.0, 52.0, 300, 900)], |_, all| {
        all.iter_mut().skip(40).take(20).for_each(|f| f.btn = vec![Button::Left]);
    });
    assert_eq!(buttons(&events), [(Button::Left, true), (Button::Left, false)]);
}

#[test]
fn a_low_finger_that_moves_is_a_finger() {
    // A thumb and a finger that land together and part: a pinch.
    let events = hand(vec![go((45.0, 52.0), (-8.0, 6.0), 0, 300), go((55.0, 35.0), (8.0, -10.0), 0, 300)]);
    assert_eq!(story(&events)[..2], ["touched", "pinch"]);
    // A second finger put low beside one, and they scroll.
    let two = |at: (f64, f64), from: u64| Finger { through: vec![(from, at), (300, at), (600, (at.0, at.1 - 30.0))] };
    let events = hand(vec![two((40.0, 40.0), 0), two((60.0, 50.0), 200)]);
    let told = story(&events);
    assert_eq!(told[told.len() - 2..], ["scroll", "lifted"], "{told:?}");
}

#[test]
fn what_lay_still_through_a_stroke_stays_out() {
    // At the side while a finger points 20 mm, and only then moving.
    let late = Finger { through: vec![(0, (3.0, 30.0)), (500, (3.0, 30.0)), (800, (40.0, 30.0))] };
    let events = hand(vec![late, go((60.0, 20.0), (20.0, 0.0), 150, 450)]);
    assert_eq!(story(&events), ["touched", "motion"]);
}
