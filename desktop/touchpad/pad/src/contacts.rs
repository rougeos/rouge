//! The fingers down, followed from one frame to the next, in millimeters.
//!
//! Which contacts count is one stage in front (`counts`). A contact is one of
//! three: a finger; held back, which may yet turn out to be a finger (begun at
//! a side edge, low beside a finger as a thumb at rest, or while somebody
//! typed); or a palm, which
//! stays out until it lifts. A held one that becomes a finger stays one. When
//! in doubt a contact is a finger: a pointer that does not move is worse than
//! a palm that gets through now and then. The places are judged by the pad's
//! size alone, so a pad that reports neither palms, sizes nor pressure works
//! the same.

use std::collections::VecDeque;

use crate::{
    Contact, Description, Tool,
    clock::Reading,
    vector::{Vector, add, dot, length, sub, times},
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


// Palms by what the pad says.

/// A contact this long or longer (its major axis) is a palm. Ours, from the
/// size of a hand: an adult's thumb is about 25 mm broad at its joint (public
/// anthropometry), and a tip on glass is less, flat or not; above that with
/// room to spare, as a finger left out is the worse mistake.
const PALM_MM: f64 = 30.0;
/// A contact that lands pressing this share of the pressure axis's range is a
/// palm: the axis has no unit, and only a hand's weight comes near its end
/// (our choice, to be felt),
const PALM_PRESSURE: f64 = 0.9;
/// judged only this long after it lands, as a finger may later press hard to
/// click.
const LANDING_US: u64 = 100_000;

// Palms and thumbs by place and movement.

/// The side edges of a built-in pad, where the heels of the hands lie: this
/// wide, or this share of a narrow pad (geometry: about half a fingertip; our
/// choice),
const EDGE_MM: f64 = 8.0;
const EDGE_SHARE: f64 = 0.08;
/// The bottom of the pad, where a thumb rests and presses: so high, or this
/// share of a low pad's height (geometry: a thumb's tip and a little; our
/// choice).
const LOW_MM: f64 = 15.0;
const LOW_SHARE: f64 = 0.25;
/// Two contacts that land within this are one hand's doing (a person's
/// fingers: a two-finger tap's land some tens of milliseconds apart),
const TOGETHER_US: u64 = 100_000;
/// and within this far apart, two fingers of it (geometry: neighbouring
/// fingertips are about 20 mm apart; twice that).
const NEAR_MM: f64 = 40.0;
/// A contact low on the pad that has lain still this long when another lands
/// higher up is a resting thumb (our choice: well over what two fingers meant
/// together land apart).
const THUMB_REST_US: u64 = 300_000;
/// A held contact that has gone this far from where it was is a finger: more
/// than a resting tip rolls (our choice, to be felt).
const HELD_MOVES_MM: f64 = 2.0;
/// One held at a side edge must leave the edge for that, or go this far: a
/// heel of the hand slides a little without meaning it (our choice).
const EDGE_GOES_MM: f64 = 8.0;
/// It is a finger too when it goes the same way as one that counts, this far
/// and at least half as far: two fingers that scroll (our choice).
const ALONG_MM: f64 = 1.5;
/// For "the same way": within 60 degrees (this is its cosine).
pub const SAME_WAY: f64 = 0.5;
/// When the fingers that count have gone this far and a held one has not
/// stirred, it is a palm for good (our choice: a short stroke).
const SURE_MM: f64 = 12.0;

// Typing.

/// A finger that was held back for typing is one once the typing is over and
/// it has gone this far: a hand that settles after a word moves less (our
/// choice, to be felt).
const TYPING_WAKE_MM: f64 = 5.0;

/// What a contact is taken for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Finger,
    Held(Held),
    Palm,
}

/// Why a contact is held back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    Edge,
    Thumb,
    Typing,
}

/// What the contacts of a frame are judged against.
pub struct Around {
    /// When the frame came.
    pub got: u64,
    pub is_down: bool,
    /// Whether a key that writes was pressed just now.
    pub is_typing: bool,
    pub is_pressure_pad: bool,
    pub is_built_in: bool,
    /// The pad's width and height, in millimeters.
    pub size: Vector,
}

pub fn is_low(at: Vector, size: Vector) -> bool {
    at[1] >= size[1] - LOW_MM.min(size[1] * LOW_SHARE)
}

fn is_at_edge(at: Vector, size: Vector) -> bool {
    let edge = EDGE_MM.min(size[0] * EDGE_SHARE);
    at[0] < edge || at[0] > size[0] - edge
}

/// Whether a finger that is not at an edge landed with this one, beside it.
fn has_neighbour(all: &[Finger], i: usize, size: Vector) -> bool {
    let f = &all[i];
    all.iter().enumerate().any(|(j, o)| {
        j != i && o.standing != Standing::Palm && !is_at_edge(o.born, size) && o.born_t.abs_diff(f.born_t) <= TOGETHER_US && length(sub(o.born, f.born)) <= NEAR_MM
    })
}

/// Whether contact `i`, low and still, is a thumb beside a finger higher up.
fn is_resting_thumb(all: &[Finger], i: usize, size: Vector) -> bool {
    let f = &all[i];
    if !is_low(f.born, size) || length(sub(f.at, f.born)) >= HELD_MOVES_MM {
        return false;
    }
    all.iter().enumerate().any(|(j, o)| {
        j != i
            && o.standing == Standing::Finger
            && !is_low(o.at, size)
            && ((f.is_new && f.born_t >= o.born_t.saturating_add(TOGETHER_US)) || (o.is_new && o.born_t >= f.born_t.saturating_add(THUMB_REST_US)))
    })
}

/// Which contacts are fingers that mean something. True when one that was a
/// finger a frame ago is none now.
pub fn counts(all: &mut [Finger], around: &Around) -> bool {
    let mut is_dropped = false;
    let mut leave = |f: &mut Finger, standing: Standing| {
        is_dropped |= f.standing == Standing::Finger && !f.is_new;
        f.standing = standing;
        (f.rest, f.beside, f.passed) = (f.at, [0.0; 2], 0.0);
    };
    // What the pad says of a contact holds, whatever its place.
    for f in all.iter_mut().filter(|f| f.standing != Standing::Palm) {
        let is_heavy = f.is_heavy
            && !around.is_down
            && !around.is_pressure_pad
            && around.got.saturating_sub(f.born_t) <= LANDING_US
            && length(sub(f.at, f.born)) < HELD_MOVES_MM;
        if f.is_marked || is_heavy {
            leave(f, Standing::Palm);
        }
    }
    for i in 0..all.len() {
        let f = &all[i];
        if f.standing != Standing::Finger || f.was_held {
            continue;
        }
        if f.is_new && around.is_typing && !around.is_down {
            leave(&mut all[i], Standing::Held(Held::Typing));
        } else if f.is_new && around.is_built_in && is_at_edge(f.born, around.size) && !has_neighbour(all, i, around.size) {
            leave(&mut all[i], Standing::Held(Held::Edge));
        } else if is_resting_thumb(all, i, around.size) {
            leave(&mut all[i], Standing::Held(Held::Thumb));
        }
    }
    // The held ones, against what the fingers did in this frame.
    let lead = all
        .iter()
        .filter(|f| f.standing == Standing::Finger && !f.is_new)
        .map(|f| f.step)
        .max_by(|a, b| length(*a).total_cmp(&length(*b)))
        .unwrap_or([0.0; 2]);
    let is_unclaimed = all.iter().all(|f| f.standing != Standing::Finger);
    for i in 0..all.len() {
        let Standing::Held(why) = all[i].standing else { continue };
        let is_neighbour = why == Held::Edge && has_neighbour(all, i, around.size);
        let f = &mut all[i];
        if why == Held::Typing {
            // A press is meant, whatever was typed before it. Beside a finger
            // that counts already, what lies here is not what meant it.
            if around.is_down && is_unclaimed {
                f.standing = Standing::Finger;
                continue;
            }
            // Measured from where it is when the typing is over.
            if around.is_typing {
                (f.rest, f.beside, f.passed) = (f.at, [0.0; 2], 0.0);
                continue;
            }
        }
        f.beside = add(f.beside, lead);
        f.passed += length(lead);
        let own = sub(f.at, f.rest);
        let (gone, beside) = (length(own), length(f.beside));
        let is_along = gone >= ALONG_MM && beside >= ALONG_MM && gone >= beside / 2.0 && dot(own, f.beside) >= SAME_WAY * gone * beside;
        let has_moved = match why {
            Held::Edge => gone >= EDGE_GOES_MM || (gone >= HELD_MOVES_MM && !is_at_edge(f.at, around.size)),
            Held::Thumb => gone >= HELD_MOVES_MM,
            Held::Typing => gone >= TYPING_WAKE_MM && (gone >= EDGE_GOES_MM || !(around.is_built_in && is_at_edge(f.at, around.size))),
        };
        if !around.is_down && (has_moved || is_along || is_neighbour) {
            (f.standing, f.was_held) = (Standing::Finger, true);
        } else if f.passed >= SURE_MM {
            f.standing = Standing::Palm;
        }
    }
    is_dropped
}

/// One finger down.
#[derive(Clone, Debug)]
pub struct Finger {
    slot: u32,
    id: i32,
    pub standing: Standing,
    /// Whether the pad calls it a palm, or it is as long as one,
    is_marked: bool,
    /// and whether it presses like one.
    is_heavy: bool,
    /// Whether it was held back and counted after all.
    was_held: bool,
    /// While held back: where it was then, and how the fingers went since.
    rest: Vector,
    beside: Vector,
    passed: f64,
    born_t: u64,
    /// When a frame last moved it.
    pub moved_at: u64,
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
    fn new(c: &Contact, at: Vector, t: u64, got: u64) -> Finger {
        Finger {
            standing: Standing::Finger,
            is_marked: false,
            is_heavy: false,
            was_held: false,
            rest: at,
            beside: [0.0; 2],
            passed: 0.0,
            born_t: got,
            moved_at: 0,
            slot: c.s, id: c.id, born: at, anchor: at, at, step: [0.0; 2], is_new: true, speed: 0.0, travel: 0.0, recent: VecDeque::from([(t, 0.0)]),
        }
    }

    /// Held back from now on, measured from where it is.
    pub fn hold(&mut self, why: Held) {
        self.standing = Standing::Held(why);
        (self.rest, self.beside, self.passed) = (self.at, [0.0; 2], 0.0);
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

/// The contacts of a frame that came at `got` and was read at `time`, each
/// followed from `before`, whose last frame was `gap` microseconds earlier.
pub fn follow(before: &mut Vec<Finger>, contacts: &[Contact], pad: &Description, time: &Reading, gap: u64, got: u64) -> Vec<Finger> {
    let t = time.at;
    let axes = &pad.header.axes;
    let mm = |v: i32, axis: &rouge_touchpad_trace::Axis| (f64::from(v) - f64::from(axis.min)) / f64::from(axis.res.max(1));
    let reach = JUMP_MM.max(FASTEST_MM_S * gap as f64 / 1e6);
    let mut now = Vec::with_capacity(contacts.len());
    for c in contacts {
        let at = [mm(c.x, &axes.x), mm(c.y, &axes.y)];
        // The same slot and id, and not farther than a finger goes: else it is
        // a lift and a new touch.
        let same = before.iter().position(|f| f.slot == c.s && f.id == c.id && length(sub(at, f.at)) <= reach);
        let mut f = match same {
            Some(i) => {
                let mut f = before.swap_remove(i);
                f.moved(at, t, time.report_after_pause);
                if f.step != [0.0; 2] {
                    f.moved_at = got;
                }
                f
            }
            None => Finger::new(c, at, t, got),
        };
        // A size with no resolution is in no unit, and says nothing here.
        let is_broad = match (c.maj, axes.touch_major) {
            (Some(major), Some(axis)) if axis.res > 0 => f64::from(major) / f64::from(axis.res) >= PALM_MM,
            _ => false,
        };
        f.is_marked = c.tool == Tool::Palm || is_broad;
        f.is_heavy = match (c.p, axes.pressure) {
            (Some(p), Some(range)) if range.max > range.min => {
                (f64::from(p) - f64::from(range.min)) / (f64::from(range.max) - f64::from(range.min)) >= PALM_PRESSURE
            }
            _ => false,
        };
        now.push(f);
    }
    now
}
