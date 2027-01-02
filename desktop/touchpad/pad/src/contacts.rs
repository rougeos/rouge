//! The fingers down, followed from one frame to the next, in millimeters.
//!
//! Which contacts count is one stage in front (`counts`), where palms and
//! thumbs will be left out (T3197).

use std::collections::VecDeque;

use crate::{
    Contact, Description,
    clock::Reading,
    vector::{Vector, length, sub, times},
};

/// A finger does not go farther than this in a second (a person's finger: a
/// flick crosses a pad at about a meter a second; twice that).
const FASTEST_MM_S: f64 = 2_000.0;
/// Nor is less than this in one frame ever taken for a jump, however close
/// two frames' times are (geometry: more than a finger goes between two
/// reports, and less than between two fingers' places on the smallest pads).
const JUMP_MM: f64 = 20.0;
/// A contact is moved only by what is beyond this from where it was held, so
/// that a sensor's tremble at rest moves nothing (our choice, to be felt).
const TREMBLE_MM: f64 = 0.06;
/// The span a finger's speed is measured over (our choice: several reports of
/// a fast pad, two or three of a slow one).
const SPEED_SPAN_US: u64 = 40_000;
/// No speed is taken over less than this, the report of a very fast pad.
const SHORTEST_US: u64 = 4_000;

/// Which contacts are fingers that mean something: all of them, until palms
/// and thumbs are told apart (T3197).
fn counts(_contact: &Contact) -> bool {
    true
}

/// One finger down.
#[derive(Clone, Debug)]
pub struct Finger {
    slot: u32,
    id: i32,
    /// Where it landed.
    pub born: Vector,
    /// Where it was when the fingers last began something new.
    pub anchor: Vector,
    /// Where it is, and how far that is from where it was a frame ago.
    pub at: Vector,
    pub step: Vector,
    /// Whether this frame is its first.
    pub is_new: bool,
    /// Millimeters a second, over its last `SPEED_SPAN_US`.
    pub speed: f64,
    /// All the way it has gone, and that at its last times.
    travel: f64,
    recent: VecDeque<(u64, f64)>,
}

impl Finger {
    fn new(c: &Contact, at: Vector, t: u64) -> Finger {
        Finger { slot: c.s, id: c.id, born: at, anchor: at, at, step: [0.0; 2], is_new: true, speed: 0.0, travel: 0.0, recent: VecDeque::from([(t, 0.0)]) }
    }

    fn moved(&mut self, to: Vector, t: u64, report_after_pause: Option<u64>) {
        let far = length(sub(to, self.at));
        self.step = if far > TREMBLE_MM { times(sub(to, self.at), (far - TREMBLE_MM) / far) } else { [0.0; 2] };
        self.at = [self.at[0] + self.step[0], self.at[1] + self.step[1]];
        self.is_new = false;
        // A movement after a pause was made in one report, not over the pause.
        if let Some(report) = report_after_pause {
            self.recent.clear();
            self.recent.push_back((t.saturating_sub(report), self.travel));
        }
        self.travel += length(self.step);
        self.recent.push_back((t, self.travel));
        while self.recent.len() > 2 && t - self.recent[1].0 >= SPEED_SPAN_US {
            self.recent.pop_front();
        }
        let (then, travel) = self.recent[0];
        self.speed = (self.travel - travel) / ((t - then).max(SHORTEST_US) as f64 / 1e6);
    }
}

/// The fingers of a frame read at `time`, each followed from `before`, whose
/// last frame was `gap` microseconds earlier. Also how many contacts were left
/// out.
pub fn follow(before: &mut Vec<Finger>, contacts: &[Contact], pad: &Description, time: &Reading, gap: u64) -> (Vec<Finger>, u32) {
    let t = time.at;
    let mm = |v: i32, axis: &rouge_touchpad_trace::Axis| (f64::from(v) - f64::from(axis.min)) / f64::from(axis.res.max(1));
    let reach = JUMP_MM.max(FASTEST_MM_S * gap as f64 / 1e6);
    let mut left_out = 0;
    let mut now = Vec::with_capacity(contacts.len());
    for c in contacts {
        if !counts(c) {
            left_out += 1;
            continue;
        }
        let at = [mm(c.x, &pad.header.axes.x), mm(c.y, &pad.header.axes.y)];
        // The same slot and id, and not farther than a finger goes: else it is
        // a lift and a new touch.
        let same = before.iter().position(|f| f.slot == c.s && f.id == c.id && length(sub(at, f.at)) <= reach);
        now.push(match same {
            Some(i) => {
                let mut f = before.swap_remove(i);
                f.moved(at, t, time.report_after_pause);
                f
            }
            None => Finger::new(c, at, t),
        });
    }
    (now, left_out)
}
