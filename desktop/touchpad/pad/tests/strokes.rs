//! Strokes: their distance and direction, at many angles, rates and sizes, and
//! frames that come unevenly.

mod common;

use common::*;
use rouge_touchpad_pad::{Frame, Settings, What};
use rouge_touchpad_trace::{
    Trace,
    synth::{self, Finger, Step},
};

/// Ways to go (right, down), all of length 1, without the C library.
const WAYS: [[f64; 2]; 10] =
    [[1.0, 0.0], [0.96, 0.28], [0.8, 0.6], [0.6, 0.8], [0.28, 0.96], [0.0, 1.0], [-0.6, 0.8], [-0.96, -0.28], [-0.8, -0.6], [0.28, -0.96]];

/// A stroke of `far` millimeters from the middle of the invented pad's half.
fn stroke(fingers: u32, way: [f64; 2], far: f64, ms: u64) -> Step {
    Step::Stroke { fingers, at: (50.0 - way[0] * far / 2.0, 30.0 - way[1] * far / 2.0), by: (way[0] * far, way[1] * far), ms }
}

/// Degrees between two directions.
fn off(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1])).to_degrees().abs()
}

#[test]
fn two_fingers_scroll_the_way_they_go_from_the_first_step() {
    println!("scroll: way, first step's error, worst step's, whole (mm of 30)");
    for way in WAYS {
        for ms in [150, 600, 2000] {
            let events = play(&invented(&[stroke(2, way, 30.0, ms)]));
            assert_eq!(story(&events), ["touched", "scroll", "lifted"], "{way:?}");
            let all = scrolls(&events);
            // Natural scrolling: turned about.
            let want = [-way[0], -way[1]];
            let whole = sum(all.iter().copied());
            let worst = all.iter().map(|s| off(want, *s)).fold(0.0, f64::max);
            println!("scroll: {way:?} {ms} ms: first {:.2}, worst {:.2} degrees, {:.3} mm", off(want, all[0]), worst, length(whole));
            // A unit of the pad is 0.025 mm, and the slowest stroke's step is 0.15 mm.
            assert!(off(want, all[0]) < 10.0, "{way:?} {ms}: {:?}", all[0]);
            assert!(off(want, whole) < 0.5, "{way:?} {ms}: {whole:?}");
            assert!((length(whole) - 30.0).abs() < 0.2, "{way:?} {ms}: {whole:?}");
            // Nothing is thrown in at once: no step over one and a half of the even ones.
            let even = 30.0 / (ms as f64 / 10.0);
            assert!(all.iter().all(|s| length(*s) < 1.6 * even + 0.05), "{way:?} {ms}: {all:?}");
        }
    }
}

#[test]
fn a_straight_scroll_is_not_turned_to_an_axis_nor_held() {
    // Five degrees off upright: the sideways part is there from the start.
    let events = play(&invented(&[stroke(2, [0.087, -0.996], 20.0, 400)]));
    let first: Vec<[f64; 2]> = scrolls(&events).into_iter().take(4).collect();
    assert!(sum(first.iter().copied())[0] < -0.1, "{first:?}");
    // And the first of it comes with the travel a tap may wobble (1.5 mm, the
    // 4th report), and with no tap to wait for within 1 mm (the 2nd).
    let began = |events: &[rouge_touchpad_pad::Event]| events.iter().find(|e| matches!(e.what, What::Scroll { .. })).unwrap().t - events[0].t;
    assert!(began(&events) <= 40_000, "{}", began(&events));
    let t = invented(&[stroke(2, [0.087, -0.996], 20.0, 400)]);
    let events = play_frames(&t, &frames(&t), Settings { tap_to_click: false, ..Settings::default() });
    assert!(began(&events) <= 20_000, "{}", began(&events));
}

#[test]
fn natural_scrolling_off_goes_with_the_fingers() {
    let t = invented(&[stroke(2, [0.0, 1.0], 20.0, 200)]);
    let settings = Settings { natural_scrolling: false, ..Settings::default() };
    assert!(sum(scrolls(&play_frames(&t, &frames(&t), settings)))[1] > 19.0);
}

#[test]
fn the_pointer_goes_the_same_at_every_angle() {
    println!("pointer: way, points of a 30 mm stroke, error of direction");
    for ms in [100, 300, 2000] {
        let straight = length(sum(motions(&play(&invented(&[stroke(1, [1.0, 0.0], 30.0, ms)]))).into_iter().map(|m| m.0)));
        for way in WAYS {
            let events = play(&invented(&[stroke(1, way, 30.0, ms)]));
            assert_eq!(story(&events), ["touched", "motion"], "{way:?}");
            let points = sum(motions(&events).into_iter().map(|m| m.0));
            println!("pointer: {ms} ms {way:?}: {:.1} points ({:.4} of straight), {:.3} degrees", length(points), length(points) / straight, off(way, points));
            assert!((length(points) / straight - 1.0).abs() < 0.01, "{way:?} {ms}: {points:?} {straight}");
            assert!(off(way, points) < 0.5, "{way:?} {ms}: {points:?}");
            assert!((length(sum(motions(&events).into_iter().map(|m| m.1))) - 30.0).abs() < 0.2);
        }
    }
}

#[test]
fn a_fast_finger_goes_farther_by_the_formula() {
    for (ms, speed) in [(2000u64, 15.0f64), (250, 120.0), (60, 500.0)] {
        let t = invented(&[stroke(1, [1.0, 0.0], 30.0, ms)]);
        let events = play(&t);
        let (points, mm) = motions(&events).into_iter().rev().nth(1).unwrap();
        let want = 4.0 + 16.0 * speed * speed / (speed * speed + 120.0 * 120.0);
        assert!((points[0] / mm[0] / want - 1.0).abs() < 0.05, "{speed}: {} {want}", points[0] / mm[0]);
        for (setting, by) in [(-1.0, 1.0 / 3.0), (1.0, 3.0), (0.5, 2.0)] {
            let other = play_frames(&t, &frames(&t), Settings { speed: setting, ..Settings::default() });
            let ratio = motions(&other)[5].0[0] / motions(&events)[5].0[0];
            assert!((ratio - by).abs() < 1e-9, "{setting}: {ratio}");
        }
    }
}

/// A quarter turn and more, by points of a circle of rational coordinates.
fn arc(x: f64, ms: u64) -> Finger {
    let through = (0..=30u64)
        .map(|k| {
            // (1 - s², 2s) / (1 + s²) goes round as s grows.
            let s = k as f64 / 20.0;
            (k * ms / 30, (x + 20.0 * (1.0 - s * s) / (1.0 + s * s), 10.0 + 20.0 * 2.0 * s / (1.0 + s * s)))
        })
        .collect();
    Finger { through }
}

#[test]
fn a_curved_stroke_is_followed() {
    let events = hand(vec![arc(30.0, 600), arc(48.0, 600)]);
    assert_eq!(story(&events), ["touched", "scroll", "lifted"]);
    let all = scrolls(&events);
    // It ends where the fingers did, turned about: from (20, 0) by the arc.
    let end = arc(0.0, 600).through[30].1;
    let whole = sum(all.iter().copied());
    assert!((whole[0] + (end.0 - 20.0)).abs() < 0.3 && (whole[1] + (end.1 - 10.0)).abs() < 0.3, "{whole:?} {end:?}");
    assert!(all.windows(2).skip(3).all(|w| off(w[0], w[1]) < 15.0), "{all:?}");
}

/// The frames as a radio might hand them over: held until the next of its
/// turns, every `every` microseconds, and then one right after another.
fn bunched(trace: &Trace, every: u64) -> Vec<Frame> {
    let mut last = 0;
    frames(trace)
        .into_iter()
        .map(|mut f| {
            f.t = (f.t.div_ceil(every) * every).max(last + 300);
            last = f.t;
            f
        })
        .collect()
}

#[test]
fn frames_that_come_in_bunches_give_no_jumps_of_speed() {
    for has_clock in [true, false] {
        for (fingers, every) in [(1, 22_500), (1, 45_000), (2, 22_500), (2, 45_000)] {
            let mut t = invented(&[stroke(fingers, [0.8, 0.6], 60.0, 800)]);
            t.header.msc = has_clock;
            let even = play(&t);
            let uneven = play_frames(&t, &bunched(&t, every), Settings::default());
            assert_eq!(story(&even), story(&uneven));
            // The even times, which a scroll's speed is taken from.
            let times: Vec<u64> = uneven.iter().filter(|e| matches!(e.what, What::Scroll { .. } | What::Motion { .. })).map(|e| e.even).collect();
            let gaps: Vec<u64> = times.windows(2).skip(20).map(|w| w[1] - w[0]).collect();
            let (least, most) = (*gaps.iter().min().unwrap(), *gaps.iter().max().unwrap());
            // Points of the pointer for a millimeter, after the start.
            let gains: Vec<f64> = motions(&uneven).iter().skip(15).map(|m| length(m.0) / length(m.1)).collect();
            let steady: Vec<f64> = motions(&even).iter().skip(15).map(|m| length(m.0) / length(m.1)).collect();
            let worst = gains.iter().zip(&steady).map(|(a, b)| (a / b - 1.0).abs()).fold(0.0, f64::max);
            let far = |e: &[rouge_touchpad_pad::Event]| length(sum(motions(e).into_iter().map(|m| m.0))) + length(sum(scrolls(e)));
            let ratio = far(&uneven) / far(&even);
            println!("bunched: clock {has_clock}, {fingers} fingers every {every} us: event gaps {least}..{most} us, gain off {worst:.3}, path {ratio:.4}");
            let (gap, gain, path) = if has_clock { ((9_000, 11_000), 0.02, 0.02) } else { ((6_000, 16_000), 0.2, 0.08) };
            assert!(least >= gap.0 && most <= gap.1, "{least}..{most}");
            assert!(worst <= gain, "{worst}");
            assert!((ratio - 1.0).abs() <= path, "{ratio}");
        }
    }
}

#[test]
fn a_first_frame_that_comes_late_changes_no_speed() {
    for has_clock in [true, false] {
        for fingers in [1, 2] {
            let mut t = invented(&[stroke(fingers, [0.8, 0.6], 60.0, 800)]);
            t.header.msc = has_clock;
            let mut all = frames(&t);
            // Held up until just before the second.
            all[0].t = all[1].t - 300;
            let (even, late) = (play(&t), play_frames(&t, &all, Settings::default()));
            assert_eq!(story(&even), story(&late));
            // The speed of each step, as it is taken from the events: millimeters over the even time.
            let speeds = |events: &[rouge_touchpad_pad::Event]| -> Vec<f64> {
                let moved: Vec<(u64, f64)> = events
                    .iter()
                    .filter_map(|e| match e.what {
                        What::Scroll { mm } => Some((e.even, length(mm))),
                        What::Motion { raw_mm, .. } => Some((e.even, length(raw_mm))),
                        _ => None,
                    })
                    .collect();
                moved.windows(2).map(|w| w[1].1 / (w[1].0 - w[0].0) as f64).collect()
            };
            let gains = |events| motions(events).into_iter().map(|m| length(m.0) / length(m.1)).collect::<Vec<f64>>();
            let off = |a: Vec<f64>, b: Vec<f64>| a.iter().zip(&b).map(|(a, b)| (a / b - 1.0).abs()).fold(0.0, f64::max);
            let (speed, gain) = (off(speeds(&late), speeds(&even)), off(gains(&late), gains(&even)));
            println!("late first frame: clock {has_clock}, {fingers} fingers: speed off {speed:.3}, gain off {gain:.3}");
            let within = if has_clock { 1e-9 } else { 0.15 };
            assert!(speed <= within && gain <= within, "{speed} {gain}");
        }
    }
}

#[test]
fn the_same_stroke_goes_the_same_way_on_other_pads() {
    let pads = [(60.0, 40.0, 20, 2), (100.0, 60.0, 40, 5), (160.0, 110.0, 100, 10), (130.0, 80.0, 12, 16)];
    for (fingers, ms) in [(1, 150), (1, 800), (2, 150), (2, 800), (3, 300)] {
        let mut all = Vec::new();
        for (width_mm, height_mm, res, slots) in pads {
            for rate_hz in [60, 90, 125, 250] {
                let pad = synth::Pad { width_mm, height_mm, res, rate_hz, slots, pressure: slots != 5 };
                let events = play(&trace(&pad, &[Step::Stroke { fingers, at: (25.0, 32.0), by: (18.0, -24.0), ms }]));
                let whole = match fingers {
                    1 => sum(motions(&events).into_iter().map(|m| m.0)),
                    2 => sum(scrolls(&events)),
                    _ => sum(events.iter().filter_map(|e| match e.what {
                        What::Swipe(rouge_touchpad_pad::Swipe::Update { mm }) => Some(mm),
                        _ => None,
                    })),
                };
                // A scroll is turned about.
                let whole = if fingers == 2 { [-whole[0], -whole[1]] } else { whole };
                all.push((width_mm, res, rate_hz, whole));
            }
        }
        let far: Vec<f64> = all.iter().map(|a| length(a.3)).collect();
        let (least, most) = (far.iter().copied().fold(f64::MAX, f64::min), far.iter().copied().fold(0.0, f64::max));
        println!("pads: {fingers} fingers, 30 mm in {ms} ms: {least:.2} to {most:.2}");
        // A pointer's distance follows the speed taken, a scroll's and a swipe's the fingers.
        let within = if fingers == 1 { 0.08 } else { 0.02 };
        assert!(most / least < 1.0 + within, "{fingers} {ms}: {all:?}");
        assert!(all.iter().all(|a| off([0.6, -0.8], a.3) < 1.5), "{all:?}");
    }
}
