//! What a pad and its way to us can do wrong, and that whatever comes, every
//! begin has one end.

mod common;

use common::*;
use rouge_touchpad_pad::{Button, Contact, Description, Event, Fact, Frame, Hold, Pad, Pinch, SecondaryClick, Settings, Swipe, Tool, What};
use rouge_touchpad_trace::synth::{self, Finger, Step};

fn one_stroke(fingers: u32) -> (rouge_touchpad_trace::Trace, Vec<Frame>) {
    let t = invented(&[Step::Stroke { fingers, at: (40.0, 10.0), by: (0.0, 40.0), ms: 400 }]);
    let f = frames(&t);
    (t, f)
}

#[test]
fn lost_frames_lose_no_distance() {
    for fingers in [1, 2] {
        let (t, mut all) = one_stroke(fingers);
        all.drain(10..18);
        let events = play_frames(&t, &all, Settings::default());
        assert_eq!(story(&events).len(), if fingers == 1 { 2 } else { 3 }, "{:?}", story(&events));
        let far = sum(motions(&events).into_iter().map(|m| m.1).chain(scrolls(&events)));
        assert!((length(far) - 40.0).abs() < 0.2, "{fingers} {far:?}");
    }
}

#[test]
fn a_contact_that_jumps_is_a_new_touch() {
    let (t, mut all) = one_stroke(1);
    // 50 mm sideways from one frame to the next, with the same slot and id.
    for f in &mut all[20..] {
        f.c.iter_mut().for_each(|c| c.x += 50 * 40);
    }
    let events = play_frames(&t, &all, Settings::default());
    assert_eq!(story(&events), ["touched", "motion", "touched", "motion"]);
    assert!(motions(&events).iter().all(|m| length(m.1) < 2.0));
}

#[test]
fn an_id_used_again_joins_nothing() {
    let steps = [
        Step::Stroke { fingers: 1, at: (10.0, 10.0), by: (10.0, 0.0), ms: 100 },
        Step::Stroke { fingers: 1, at: (80.0, 40.0), by: (10.0, 0.0), ms: 100 },
    ];
    let t = invented(&steps);
    let mut all = frames(&t);
    all.iter_mut().flat_map(|f| &mut f.c).for_each(|c| c.id = 7);
    let events = play_frames(&t, &all, Settings::default());
    assert_eq!(story(&events), ["touched", "motion", "touched", "motion"]);
    // And with the lift between them lost too.
    all.retain(|f| !f.c.is_empty());
    let events = play_frames(&t, &all, Settings::default());
    assert_eq!(story(&events), ["touched", "motion", "touched", "motion"]);
    assert!(motions(&events).iter().all(|m| length(m.1) < 2.0));
}

#[test]
fn time_that_goes_back() {
    let (t, mut all) = one_stroke(2);
    // A little: taken as no time.
    all[20].t = all[19].t - 3_000;
    let events = play_frames(&t, &all, Settings::default());
    assert_eq!(story(&events), ["touched", "scroll", "lifted"]);
    assert!(events.windows(2).all(|w| w[0].t <= w[1].t));
    // Far: the clock started over, and so does the pad.
    let (t, mut all) = one_stroke(2);
    all.iter_mut().for_each(|f| f.t += 10_000_000);
    all[20..].iter_mut().for_each(|f| f.t -= 9_000_000);
    let events = play_frames(&t, &all, Settings::default());
    assert_eq!(story(&events), ["touched", "scroll", "scroll cancelled", "touched", "scroll", "lifted"]);
}

/// A generator of numbers that is the same everywhere (xorshift).
struct Dice(u64);

impl Dice {
    fn up_to(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

#[derive(Default)]
struct Open {
    gesture: Option<&'static str>,
    /// The buttons down, told and not yet let go.
    down: Vec<Button>,
    /// Fingers on the pad at the last frame.
    count: usize,
    /// Fingers left over from a gesture: how many, and an even time no later
    /// than when they were so many.
    left: Option<(usize, u64)>,
    /// The latest even time told.
    even: u64,
}

/// What one call of the pad was.
#[derive(Clone, Copy)]
struct Call {
    /// `end`, or the end of all that a clock that starts over brings.
    is_end: bool,
    is_frame: bool,
    count: usize,
}

impl Open {
    /// What one call told, together.
    fn call(&mut self, call: Call, told: &[Event], seed: u64) {
        let before = self.count;
        let is_touch = told.iter().any(|e| e.what == What::Touched);
        if call.is_end {
            (self.count, self.left) = (0, None);
        } else if call.is_frame {
            self.count = call.count;
            if is_touch || call.count > before || self.left.is_some_and(|l| call.count == 0 || call.count > l.0) {
                self.left = None;
            }
        }
        let is_pressed = told.iter().any(|e| matches!(e.what, What::Button { is_down: true, .. }));
        for e in told {
            // A button ends what was left over.
            if matches!(e.what, What::Button { .. }) {
                self.left = None;
            }
            if let What::ScrollLifted { is_cancelled } = e.what {
                // Cancelled by an end, a press or fingers added; not by fingers lifted.
                let is_lift = !call.is_end && !is_pressed && (call.count < before || call.count == 0 || is_touch);
                assert_eq!(is_cancelled, !is_lift, "seed {seed}: at {}, {before} fingers to {}", e.t, call.count);
            }
            match (self.left, e.what) {
                (Some((1, since)), What::Motion { .. }) => assert!(e.even >= since + 100_000, "seed {seed}: moved {} us after", e.even - since),
                (Some((1, _)), What::Hold(Hold::Begin { .. })) => panic!("seed {seed}: a hold of a finger left over"),
                (Some((2.., _)), What::Motion { .. } | What::Scroll { .. } | What::Hold(Hold::Begin { .. }) | What::Pinch(Pinch::Begin) | What::Swipe(Swipe::Begin { .. })) => {
                    panic!("seed {seed}: {:?} of fingers left over", e.what)
                }
                _ => {}
            }
            self.take(e, seed);
            let is_over = matches!(e.what, What::ScrollLifted { .. } | What::Pinch(Pinch::End { .. }) | What::Swipe(Swipe::End { .. }));
            if is_over && call.is_frame && !call.is_end && !is_touch && call.count > 0 && call.count < before {
                self.left = Some((call.count, e.even));
            }
        }
        self.even = told.last().map_or(self.even, |e| e.even);
        // Of those, fewer are left.
        if call.is_frame && self.left.is_some_and(|l| call.count < l.0) {
            self.left = (call.count > 0).then_some((call.count, self.even));
        }
    }

    fn take(&mut self, e: &Event, seed: u64) {
        let is_idle = self.gesture.is_none();
        let mut step = |kind: &'static str, begins: bool, ends: bool| {
            if begins {
                assert_eq!(self.gesture, None, "seed {seed}: {kind} begins within another, at {}", e.t);
                self.gesture = Some(kind);
            }
            assert_eq!(self.gesture, Some(kind), "seed {seed}: {:?} at {}", e.what, e.t);
            if ends {
                self.gesture = None;
            }
        };
        match e.what {
            What::Touched | What::Motion { .. } => assert_eq!(self.gesture, None, "seed {seed}: {:?} at {}", e.what, e.t),
            What::Button { which, is_down } => {
                assert_ne!(self.down.contains(&which), is_down, "seed {seed}: {:?} at {}", e.what, e.t);
                self.down.retain(|b| *b != which);
                if is_down {
                    assert_eq!(self.gesture, None, "seed {seed}: pressed in a gesture, at {}", e.t);
                    self.down.push(which);
                }
            }
            What::Scroll { mm } => {
                assert!(mm.iter().all(|v| v.abs() < 200.0), "seed {seed}: {mm:?}");
                step("scroll", is_idle, false);
            }
            What::ScrollLifted { .. } => step("scroll", false, true),
            What::Hold(Hold::Begin { .. }) => step("hold", true, false),
            What::Hold(Hold::End { .. }) => step("hold", false, true),
            What::Pinch(Pinch::Begin) => step("pinch", true, false),
            What::Pinch(Pinch::Update { scale, rotation, .. }) => {
                assert!(scale.is_finite() && scale > 0.0 && rotation.abs() <= 180.0, "seed {seed}: {scale} {rotation}");
                step("pinch", false, false);
            }
            What::Pinch(Pinch::End { .. }) => step("pinch", false, true),
            What::Swipe(Swipe::Begin { .. }) => step("swipe", true, false),
            What::Swipe(Swipe::Update { .. }) => step("swipe", false, false),
            What::Swipe(Swipe::End { .. }) => step("swipe", false, true),
        }
    }
}

#[test]
fn for_any_frames_every_begin_has_one_end() {
    let mut events_seen = [0usize; 2];
    for seed in 1..4000u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let slots = 1 + dice.up_to(10) as u32;
        let mut header = trace(&synth::Pad { slots, ..synth::Pad::invented() }, &[]).header;
        header.msc = dice.up_to(2) == 0;
        let settings = Settings { tap_and_drag: dice.up_to(2) == 0, ..Settings::default() };
        let mut pad = Pad::new(&Description { header, is_built_in: true }, settings);
        let (mut out, mut open) = (Vec::new(), Open::default());
        let mut t = 5_000_000u64;
        let mut fingers: Vec<Contact> = Vec::new();
        let mut way = (0i32, 0i32);
        let mut btn = Vec::new();
        // The latest frame's time and the latest given at all, and the last one told.
        let (mut got, mut latest, mut told) = (0u64, 0u64, 0u64);
        for _ in 0..300 {
            match dice.up_to(100) {
                // Time: uneven, now and then a pause, now and then back.
                0 => t = t.saturating_sub(dice.up_to(3_000_000)),
                1..6 => t += dice.up_to(400_000),
                6..20 => t += dice.up_to(500),
                _ => t += 4_000 + dice.up_to(14_000),
            }
            match dice.up_to(100) {
                0..5 if fingers.len() < slots as usize => {
                    let s = (0..slots).find(|s| fingers.iter().all(|f| f.s != *s)).unwrap();
                    // Ids from a handful, so that they come again.
                    // Away from the edges and the bottom, so that every one counts.
                    let (x, y) = (400 + dice.up_to(3200) as i32, 200 + dice.up_to(1500) as i32);
                    fingers.push(Contact { s, id: dice.up_to(4) as i32, x, y, p: None, maj: None, min: None, o: None, tool: Tool::Finger });
                }
                5..8 if !fingers.is_empty() => {
                    fingers.remove(dice.up_to(fingers.len() as u64) as usize);
                }
                8..9 => fingers.clear(),
                9..12 if !fingers.is_empty() => {
                    let i = dice.up_to(fingers.len() as u64) as usize;
                    fingers[i].x = 400 + dice.up_to(3200) as i32;
                }
                12..14 => btn = if btn.is_empty() { vec![Button::Left] } else { vec![] },
                14..18 => way = (dice.up_to(81) as i32 - 40, dice.up_to(81) as i32 - 40),
                _ => {}
            }
            // Together for the most, and each a little its own way.
            for f in &mut fingers {
                let own = if f.s % 2 == 0 && seed % 3 == 0 { -1 } else { 1 };
                f.x += way.0 * own + dice.up_to(5) as i32 - 2;
                f.y += way.1 * own + dice.up_to(5) as i32 - 2;
                (f.x, f.y) = (f.x.clamp(400, 3600), f.y.clamp(200, 1700));
            }
            let n = (fingers.len() as u32 + u32::from(dice.up_to(50) == 0)).min(5);
            let mut call = Call { is_end: false, is_frame: false, count: fingers.len().max(n as usize) };
            if dice.up_to(200) == 0 {
                pad.fact(Fact::Glide(dice.up_to(2) == 0), t, &mut out);
            }
            match dice.up_to(100) {
                0 => pad.tick(t, &mut out),
                1 if dice.up_to(4) == 0 => {
                    call.is_end = true;
                    pad.end(t, &mut out);
                }
                _ => {
                    call.is_frame = true;
                    // Far back: the clock started over, and so do the events' times.
                    if t + 1_000_000 < got {
                        pad.frame(&Frame { t, msc: Some(t % 5_000_000), c: fingers.clone(), btn: btn.clone(), n }, &mut out);
                        // The end of what was going on is still of the old time.
                        let touched = out.iter().position(|e| e.what == What::Touched).unwrap_or(out.len());
                        let rest = out.split_off(touched);
                        events_seen[1] += out.len() + rest.len();
                        open.call(Call { is_end: true, is_frame: false, count: 0 }, &out, seed);
                        open.call(Call { is_end: false, is_frame: true, count: fingers.len().max(n as usize) }, &rest, seed);
                        out.clear();
                        (got, latest, told) = (t, t, 0);
                        continue;
                    }
                    got = got.max(t);
                    pad.frame(&Frame { t, msc: Some(t % 5_000_000), c: fingers.clone(), btn: btn.clone(), n }, &mut out);
                }
            }
            latest = latest.max(t);
            let told_now = std::mem::take(&mut out);
            for e in &told_now {
                assert!(told <= e.t && e.t <= latest, "seed {seed}: {} after {told}, latest {latest}", e.t);
                told = e.t;
                events_seen[usize::from(!matches!(e.what, What::Touched))] += 1;
            }
            open.call(call, &told_now, seed);
        }
        pad.end(t, &mut out);
        open.call(Call { is_end: true, is_frame: false, count: 0 }, &out, seed);
        assert_eq!((open.gesture, open.down.len()), (None, 0), "seed {seed}");
    }
    assert!(events_seen[1] > 100_000, "{events_seen:?}");
}

/// Anything at all: any place, palms, buttons of either kind of pad, every
/// fact and every setting. What is pressed is let go, every begin has one end,
/// and a shut lid lets nothing through.
#[test]
fn for_anything_at_all_every_press_has_a_release() {
    let mut told_in_all = 0;
    for seed in 1..4000u64 {
        let mut dice = Dice(seed.wrapping_mul(0xd129_0e3b_59a1_77c5) | 1);
        let mut header = trace(&synth::Pad::invented(), &[]).header;
        header.msc = dice.up_to(2) == 0;
        let is_own_buttons = dice.up_to(4) == 0;
        if is_own_buttons {
            header.buttons = vec![Button::Left, Button::Right, Button::Middle];
        }
        let is_built_in = dice.up_to(4) != 0;
        let mut pad = Pad::new(&Description { header, is_built_in }, Settings::default());
        let (mut out, mut open) = (Vec::new(), Open::default());
        let (mut t, mut told, mut is_shut) = (5_000_000u64, 0u64, false);
        let mut fingers: Vec<Contact> = Vec::new();
        let mut btn = Vec::new();
        for _ in 0..300 {
            t += match dice.up_to(100) {
                0..4 => dice.up_to(500_000),
                4..12 => dice.up_to(500),
                _ => 4_000 + dice.up_to(14_000),
            };
            match dice.up_to(100) {
                0..8 if fingers.len() < 5 => {
                    let s = (0..5).find(|s| fingers.iter().all(|f| f.s != *s)).unwrap();
                    let (x, y) = (dice.up_to(4000) as i32, dice.up_to(2400) as i32);
                    fingers.push(Contact { s, id: dice.up_to(1000) as i32, x, y, p: None, maj: None, min: None, o: None, tool: Tool::Finger });
                }
                8..14 if !fingers.is_empty() => {
                    fingers.remove(dice.up_to(fingers.len() as u64) as usize);
                }
                14..16 => fingers.clear(),
                16..18 if !fingers.is_empty() => {
                    let i = dice.up_to(fingers.len() as u64) as usize;
                    fingers[i].tool = if dice.up_to(2) == 0 { Tool::Palm } else { Tool::Finger };
                }
                18..22 => {
                    let all = [Button::Left, Button::Right, Button::Middle];
                    let one = all[if is_own_buttons { dice.up_to(3) as usize } else { 0 }];
                    if btn.contains(&one) {
                        btn.retain(|b| *b != one);
                    } else {
                        btn.push(one);
                    }
                }
                _ => {}
            }
            for f in &mut fingers {
                // Half of them lie still.
                if f.id % 2 == 0 {
                    f.x += dice.up_to(61) as i32 - 30;
                    f.y += dice.up_to(61) as i32 - 30;
                }
            }
            if dice.up_to(40) == 0 {
                let fact = match dice.up_to(5) {
                    0 => Fact::Key { is_typing: dice.up_to(2) == 0 },
                    1 => {
                        is_shut = dice.up_to(3) == 0;
                        Fact::Lid(is_shut)
                    }
                    2 => Fact::Glide(dice.up_to(2) == 0),
                    _ => Fact::Settings(Settings {
                        tap_to_click: dice.up_to(3) != 0,
                        tap_and_drag: dice.up_to(2) == 0,
                        disable_while_typing: dice.up_to(3) != 0,
                        secondary_click: [SecondaryClick::TwoFingers, SecondaryClick::BottomRight, SecondaryClick::BottomLeft][dice.up_to(3) as usize],
                        ..Settings::default()
                    }),
                };
                pad.fact(fact, t, &mut out);
            }
            let before_frame = out.len();
            match dice.up_to(100) {
                0..3 => pad.tick(t, &mut out),
                3 => pad.end(t, &mut out),
                _ => {
                    pad.frame(&Frame { t, msc: Some(t % 5_000_000), c: fingers.clone(), btn: btn.clone(), n: fingers.len() as u32 }, &mut out);
                    assert!(!(is_built_in && is_shut) || out.len() == before_frame, "seed {seed}: told with the lid shut: {out:?}");
                }
            }
            for e in out.drain(..) {
                assert!(told <= e.t && e.t <= t, "seed {seed}: {} after {told}, at {t}", e.t);
                told = e.t;
                told_in_all += 1;
                open.take(&e, seed);
            }
        }
        pad.end(t, &mut out);
        out.iter().for_each(|e| open.take(e, seed));
        assert_eq!((open.gesture, open.down.len()), (None, 0), "seed {seed}");
    }
    assert!(told_in_all > 50_000, "{told_in_all}");
}

#[test]
fn the_same_frames_give_the_same_events_on_every_machine() {
    let across = |x: f64, by: f64, from: u64| Finger::line((x, 40.0), (by, -17.0), from, from + 250);
    let mut t = invented(&[
        Step::Stroke { fingers: 1, at: (20.0, 20.0), by: (31.0, 17.0), ms: 230 },
        Step::Stroke { fingers: 2, at: (60.0, 40.0), by: (-23.0, -29.0), ms: 170 },
        Step::Rest { fingers: 2, at: (50.0, 30.0), ms: 400 },
        Step::Hand { fingers: vec![across(30.0, -7.0, 0), across(60.0, 9.0, 10)] },
        Step::Hand { fingers: vec![across(20.0, 11.0, 0), across(40.0, 11.0, 0), across(60.0, 11.0, 0)] },
        Step::Pinch { at: (50.0, 30.0), from: 20.0, to: 43.0, ms: 300 },
        Step::Tap { fingers: 2, at: (50.0, 30.0), ms: 70 },
        Step::Click { at: (80.0, 52.0), ms: 90 },
        // A thumb at rest, and a finger that points.
        Step::Hand { fingers: vec![Finger::line((45.0, 52.0), (0.0, 0.0), 0, 900), across(30.0, 13.0, 500)] },
        // One lifts, and the other goes on.
        Step::Hand { fingers: vec![across(30.0, 8.0, 0), Finger::line((60.0, 40.0), (3.0, -30.0), 0, 500)] },
    ]);
    let mut events = play(&t);
    t.header.msc = false;
    events.extend(play(&t));
    // FNV-1a of the events as written: a number is written so that it reads back to the same bits.
    let hash = format!("{events:?}").bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    // A change of any value changes this: take the new one from the failure,
    // and it then holds on every machine or the library is not the same on all.
    println!("events: {} hash {hash:#018x}", events.len());
    assert_eq!(hash, 0x5ded_485e_a886_ece9, "{} events", events.len());
}

#[test]
fn a_frame_takes_little_time() {
    let five = |k: u64| (0..5).map(|i| Finger::line((15.0 + 16.0 * f64::from(i), 10.0), (5.0, 30.0), k, k + 2000)).collect();
    for (name, steps) in [
        ("one finger", vec![Step::Stroke { fingers: 1, at: (10.0, 10.0), by: (60.0, 40.0), ms: 20_000 }]),
        ("two fingers", vec![Step::Stroke { fingers: 2, at: (30.0, 10.0), by: (20.0, 40.0), ms: 20_000 }]),
        ("a pinch", vec![Step::Pinch { at: (50.0, 30.0), from: 20.0, to: 80.0, ms: 20_000 }]),
        ("five", vec![Step::Hand { fingers: five(0) }]),
        ("a thumb, a palm's place and two", vec![Step::Hand {
            fingers: [(45.0, 55.0), (3.0, 30.0), (40.0, 10.0), (60.0, 10.0)].map(|at| Finger::line(at, (0.0, if at.1 < 20.0 { 30.0 } else { 0.0 }), 0, 20_000)).into(),
        }]),
    ] {
        let t = invented(&steps);
        let mut took = Vec::new();
        for _ in 0..20 {
            let mut pad = Pad::new(&Description { header: t.header.clone(), is_built_in: true }, Settings::default());
            let mut out = Vec::with_capacity(16);
            for f in frames(&t) {
                out.clear();
                let from = std::time::Instant::now();
                pad.frame(&f, &mut out);
                took.push(from.elapsed());
            }
        }
        took.sort();
        let p99 = took[took.len() * 99 / 100];
        println!("time: {name}: {} frames, median {:?}, 99th {:?}", took.len(), took[took.len() / 2], p99);
        assert!(p99.as_micros() < 200, "{name}: {p99:?}");
    }
}
