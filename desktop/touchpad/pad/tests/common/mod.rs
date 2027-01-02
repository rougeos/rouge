//! Traces played into a `Pad` as the compositor would: every frame, and a
//! tick when the pad asked for one before the next.

#![allow(dead_code)] // each test file uses its part

use rouge_touchpad_pad::{Description, Event, Fact, Frame, Pad, Settings, What};
use rouge_touchpad_trace::{
    Line, Trace,
    synth::{self, Finger, Step},
};

pub fn frames(trace: &Trace) -> Vec<Frame> {
    trace.lines.iter().filter_map(|l| if let Line::F(f) = l { Some(f.clone()) } else { None }).collect()
}

pub fn play_frames(trace: &Trace, frames: &[Frame], settings: Settings) -> Vec<Event> {
    play_with(trace, frames, settings, &[])
}

/// With facts, each given before the first frame that is not earlier.
pub fn play_with(trace: &Trace, frames: &[Frame], settings: Settings, facts: &[(u64, Fact)]) -> Vec<Event> {
    let mut facts = facts.iter().peekable();
    let mut pad = Pad::new(&Description { header: trace.header.clone(), is_built_in: true }, settings);
    let mut out = Vec::new();
    let (mut latest, mut told) = (0, 0);
    for f in frames {
        // A clock that starts over does so for the events too.
        let mut last_of_old = None;
        if f.t + 1_000_000 < latest {
            (latest, last_of_old, told) = (0, Some(told), 0);
        }
        while let Some(due) = pad.wake_at().filter(|due| *due <= f.t) {
            pad.tick(due, &mut out);
        }
        while let Some((at, fact)) = facts.next_if(|(at, _)| *at <= f.t) {
            pad.fact(*fact, *at, &mut out);
        }
        let before = out.len();
        pad.frame(f, &mut out);
        latest = latest.max(f.t);
        // An event is never ahead of what made it, and time never goes back.
        for e in out[before..].iter().filter(|e| Some(e.t) != last_of_old) {
            assert!(e.t <= latest && (e.t >= told || latest == f.t), "an event at {} after {told}, by a frame at {}", e.t, f.t);
            told = e.t;
        }
    }
    while let Some(due) = pad.wake_at() {
        pad.tick(due, &mut out);
    }
    out
}

pub fn play(trace: &Trace) -> Vec<Event> {
    play_frames(trace, &frames(trace), Settings::default())
}

pub fn trace(pad: &synth::Pad, steps: &[Step]) -> Trace {
    synth::generate(pad, 1_000_000, steps)
}

pub fn invented(steps: &[Step]) -> Trace {
    trace(&synth::Pad::invented(), steps)
}

pub fn hand(fingers: Vec<Finger>) -> Vec<Event> {
    play(&invented(&[Step::Hand { fingers }]))
}

pub fn scrolls(events: &[Event]) -> Vec<[f64; 2]> {
    events.iter().filter_map(|e| if let What::Scroll { mm } = e.what { Some(mm) } else { None }).collect()
}

/// (points, millimeters) of each movement of the pointer.
pub fn motions(events: &[Event]) -> Vec<([f64; 2], [f64; 2])> {
    events.iter().filter_map(|e| if let What::Motion { points, raw_mm } = e.what { Some((points, raw_mm)) } else { None }).collect()
}

pub fn sum(all: impl IntoIterator<Item = [f64; 2]>) -> [f64; 2] {
    all.into_iter().fold([0.0; 2], |s, v| [s[0] + v[0], s[1] + v[1]])
}

pub fn length(v: [f64; 2]) -> f64 {
    v[0].hypot(v[1])
}

/// What happened, without times and amounts, each run of the same once.
pub fn story(events: &[Event]) -> Vec<String> {
    use rouge_touchpad_pad::{Hold, Pinch, Swipe};
    let mut all: Vec<String> = events
        .iter()
        .map(|e| match e.what {
            What::Touched => "touched".into(),
            What::Motion { .. } => "motion".into(),
            What::Button { is_down, .. } => if is_down { "down".into() } else { "up".into() },
            What::Scroll { .. } => "scroll".into(),
            What::ScrollLifted { is_cancelled } => if is_cancelled { "scroll cancelled".into() } else { "lifted".into() },
            What::Hold(Hold::Begin { fingers }) => format!("hold {fingers}"),
            What::Hold(Hold::End { is_cancelled }) => if is_cancelled { "hold cancelled".into() } else { "hold end".into() },
            What::Pinch(Pinch::Begin) => "pinch".into(),
            What::Pinch(Pinch::Update { .. }) => "pinching".into(),
            What::Pinch(Pinch::End { is_cancelled }) => if is_cancelled { "pinch cancelled".into() } else { "pinch end".into() },
            What::Swipe(Swipe::Begin { fingers }) => format!("swipe {fingers}"),
            What::Swipe(Swipe::Update { .. }) => "swiping".into(),
            What::Swipe(Swipe::End { is_cancelled }) => if is_cancelled { "swipe cancelled".into() } else { "swipe end".into() },
        })
        .collect();
    all.dedup();
    all
}
