//! Synthetic traces: a script of strokes, taps, clicks and pinches made into
//! a trace on an invented pad, to the microsecond and the same every time.
//! They are what the checks replay, and the only traces kept in the
//! repository: every figure of their pad is made up, and the header says so
//! (`invented`).
//!
//! Each script step is a gesture from touch to lift, its frames at the pad's
//! report rate. Beside the contacts, the generator writes `lib` lines: a
//! stand-in for what the stock input library would make of the gesture, so
//! that the replay has something to send at stage 1. The stand-in is ours and
//! plain (one finger moves the pointer, two scroll, three or more swipe, two
//! pinch; a tap is a click at the lift; a resting hand is a hold); it follows
//! none of the library's own rules or thresholds and is not a model of them.

use crate::{
    Axes, Axis, Button, Clock, Contact, Frame, Header, Lib, LibBy, LibEvent, LibInfo, Line, Origin, Prop, Range, ScrollSource, Tool,
    Trace, VERSION,
};

/// The invented pad a synthetic trace is made on.
#[derive(Clone, Debug)]
pub struct Pad {
    pub width_mm: f64,
    pub height_mm: f64,
    /// Units a millimeter, on both axes.
    pub res: i32,
    /// Reports a second.
    pub rate_hz: u32,
    pub slots: u32,
    /// Whether it reports pressure (a constant while down).
    pub pressure: bool,
}

impl Pad {
    /// Round, made-up figures: no real pad's.
    pub fn invented() -> Pad {
        Pad { width_mm: 100.0, height_mm: 60.0, res: 40, rate_hz: 100, slots: 5, pressure: true }
    }

    fn period_us(&self) -> u64 {
        1_000_000 / u64::from(self.rate_hz)
    }

    fn header(&self) -> Header {
        let axis = |mm: f64| Axis { min: 0, max: (mm * f64::from(self.res)).round() as i32, res: self.res };
        Header {
            v: VERSION,
            clock: Clock::Monotonic,
            origin: Origin::Generator,
            invented: true,
            axes: Axes {
                x: axis(self.width_mm),
                y: axis(self.height_mm),
                pressure: self.pressure.then_some(Range { min: 0, max: 255 }),
                touch_major: None,
                touch_minor: None,
                orientation: None,
            },
            slots: self.slots,
            props: vec![Prop::Pointer, Prop::Buttonpad],
            buttons: vec![Button::Left],
            fingers: 5,
            msc: true,
            haptic: false,
            lib: Some(LibInfo { by: LibBy::Generator, tap_to_click: Some(true), tap_and_drag: Some(false), natural_scrolling: None, speed: None }),
        }
    }
}

/// The stand-in's units a millimeter of finger travel, for motion and scroll
/// (invented, a round number).
pub const LIB_UNITS_PER_MM: f64 = 10.0;

/// A place on the pad, or a distance, in millimeters (x to the right, y
/// down, as the pad reports).
pub type Mm = (f64, f64);

/// One gesture, from touch to lift (or a pause).
#[derive(Clone, Debug)]
pub enum Step {
    /// Nothing on the pad for a while.
    Wait { ms: u64 },
    /// Fingers down and still, then lifted.
    Rest { fingers: u32, at: Mm, ms: u64 },
    /// Fingers down, moved together by `by` at an even speed over `ms`, and
    /// lifted still moving.
    Stroke { fingers: u32, at: Mm, by: Mm, ms: u64 },
    /// Fingers down and up again, still.
    Tap { fingers: u32, at: Mm, ms: u64 },
    /// One finger down, the pad pressed for `ms`, released, lifted.
    Click { at: Mm, ms: u64 },
    /// Fingers side by side down, the pad pressed for `ms`, released, lifted. No `lib` lines.
    Press { fingers: u32, at: Mm, ms: u64 },
    /// Two fingers side by side, their gap from `from` to `to` millimeters.
    Pinch { at: Mm, from: f64, to: f64, ms: u64 },
    /// Any fingers, each on its own way and in its own time. No `lib` lines.
    Hand { fingers: Vec<Finger> },
}

/// One finger's way: where it is at each of these times (milliseconds from the
/// step's start, rising), straight in between. It touches at the first and
/// lifts after the last.
#[derive(Clone, Debug)]
pub struct Finger {
    pub through: Vec<(u64, Mm)>,
}

impl Finger {
    /// From `at`, by `by` at an even speed, down from `from` to `to` ms.
    pub fn line(at: Mm, by: Mm, from: u64, to: u64) -> Finger {
        Finger { through: vec![(from, at), (to, (at.0 + by.0, at.1 + by.1))] }
    }

    fn place(&self, ms: f64) -> Option<Mm> {
        let first = self.through.first()?;
        if ms < first.0 as f64 {
            return None;
        }
        let next = self.through.iter().position(|(t, _)| *t as f64 >= ms)?;
        let (b_t, b) = self.through[next];
        let (a_t, a) = self.through[next.saturating_sub(1)];
        let f = if b_t == a_t { 0.0 } else { (ms - a_t as f64) / (b_t - a_t) as f64 };
        Some((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f))
    }
}

/// Fingers' places: side by side, 18 mm apart, centred on `at`.
fn spread(at: Mm, fingers: u32, gap: f64) -> Vec<Mm> {
    (0..fingers).map(|i| (at.0 + (f64::from(i) - f64::from(fingers - 1) / 2.0) * gap, at.1)).collect()
}

struct Gen<'a> {
    pad: &'a Pad,
    header: Header,
    start: u64,
    t: u64,
    next_id: i32,
    lines: Vec<Line>,
}

impl Gen<'_> {
    fn units(&self, v: f64, axis: &Axis) -> i32 {
        ((v * f64::from(axis.res)).round() as i32 + axis.min).clamp(axis.min, axis.max)
    }

    fn contact(&self, s: u32, id: i32, p: Mm) -> Contact {
        Contact {
            s,
            id,
            x: self.units(p.0, &self.header.axes.x),
            y: self.units(p.1, &self.header.axes.y),
            p: self.pad.pressure.then_some(40),
            maj: None,
            min: None,
            o: None,
            tool: Tool::Finger,
        }
    }

    /// One frame at the current time with these places (ids from `ids`).
    fn frame(&mut self, at: &[Mm], ids: &[i32], btn: bool) {
        let c = at
            .iter()
            .zip(ids)
            .enumerate()
            .map(|(s, (p, id))| self.contact(s as u32, *id, *p))
            .collect();
        let btn = if btn { vec![Button::Left] } else { vec![] };
        self.lines.push(Line::F(Frame { t: self.t, msc: Some(self.t - self.start), c, btn, n: at.len() as u32 }));
    }

    fn lib(&mut self, ev: LibEvent) {
        self.lines.push(Line::Lib(Lib { t: self.t, ev }));
    }

    fn ids(&mut self, n: u32) -> Vec<i32> {
        (0..n)
            .map(|_| {
                self.next_id += 1;
                self.next_id
            })
            .collect()
    }

    fn tick(&mut self) {
        self.t += self.pad.period_us();
    }

    /// Fingers down at `places(0)`, moved through `places(k / n)` for k from
    /// 1 to n frames, then lifted: `on` is told of each frame (0 the touch,
    /// n + 1 the lift) and what moved since the frame before, in mm.
    fn gesture(&mut self, fingers: u32, ms: u64, places: impl Fn(f64) -> Vec<Mm>, mut on: impl FnMut(&mut Self, u64, u64, &[Mm], &[Mm])) {
        let n = (ms * 1000 / self.pad.period_us()).max(1);
        let ids = self.ids(fingers);
        let mut last = places(0.0);
        self.frame(&last, &ids, false);
        on(self, 0, n, &last, &vec![(0.0, 0.0); last.len()]);
        for k in 1..=n {
            self.tick();
            let now = places(k as f64 / n as f64);
            let moved: Vec<Mm> = now.iter().zip(&last).map(|(a, b)| (a.0 - b.0, a.1 - b.1)).collect();
            self.frame(&now, &ids, false);
            on(self, k, n, &now, &moved);
            last = now;
        }
        self.tick();
        self.frame(&[], &[], false);
        on(self, n + 1, n, &[], &[]);
        self.tick();
    }

    /// Fingers that come and go: each takes the first free slot, and one for
    /// which there is none is only counted until there is.
    fn hand(&mut self, fingers: &[Finger]) {
        let end = fingers.iter().filter_map(|f| f.through.last()).map(|p| p.0).max().unwrap_or(0);
        let mut held: Vec<Option<(u32, i32)>> = vec![None; fingers.len()];
        let start = self.t;
        while self.t - start <= end * 1000 {
            let ms = (self.t - start) as f64 / 1000.0;
            let places: Vec<Option<Mm>> = fingers.iter().map(|f| f.place(ms)).collect();
            for (h, p) in held.iter_mut().zip(&places) {
                if p.is_none() {
                    *h = None;
                }
            }
            for (i, p) in places.iter().enumerate() {
                if p.is_some() && held[i].is_none() {
                    let free = (0..self.pad.slots).find(|s| !held.iter().flatten().any(|h| h.0 == *s));
                    held[i] = free.map(|slot| (slot, self.ids(1)[0]));
                }
            }
            let c = held.iter().zip(&places).filter_map(|(h, p)| Some(self.contact((*h)?.0, (*h)?.1, (*p)?))).collect();
            let n = places.iter().flatten().count().min(self.header.fingers as usize) as u32;
            self.lines.push(Line::F(Frame { t: self.t, msc: Some(self.t - self.start), c, btn: vec![], n }));
            self.tick();
        }
        self.frame(&[], &[], false);
        self.tick();
    }

    fn step(&mut self, s: &Step) {
        match *s {
            Step::Hand { ref fingers } => self.hand(fingers),
            Step::Wait { ms } => self.t += ms * 1000,
            Step::Rest { fingers, at, ms } => self.gesture(fingers, ms, |_| spread(at, fingers, 18.0), |g, k, n, _, _| {
                if k == 0 {
                    g.lib(LibEvent::HoldBegin { fingers });
                } else if k == n + 1 {
                    g.lib(LibEvent::HoldEnd { cancelled: false });
                }
            }),
            Step::Tap { fingers, at, ms } => self.gesture(fingers, ms, |_| spread(at, fingers, 18.0), |g, k, n, _, _| {
                if k == n + 1 {
                    let button = if fingers == 2 { Button::Right } else { Button::Left };
                    g.lib(LibEvent::Button { button, pressed: true });
                    g.lib(LibEvent::Button { button, pressed: false });
                }
            }),
            Step::Stroke { fingers, at, by, ms } => {
                let places = |f: f64| spread((at.0 + by.0 * f, at.1 + by.1 * f), fingers, 18.0);
                self.gesture(fingers, ms, places, |g, k, n, _, moved| {
                    let mean = if moved.is_empty() {
                        (0.0, 0.0)
                    } else {
                        let m = moved.len() as f64;
                        (moved.iter().map(|d| d.0).sum::<f64>() / m, moved.iter().map(|d| d.1).sum::<f64>() / m)
                    };
                    let (dx, dy) = (mean.0 * LIB_UNITS_PER_MM, mean.1 * LIB_UNITS_PER_MM);
                    let axes = (by.0 != 0.0, by.1 != 0.0);
                    match (fingers, k) {
                        (2, 0) => g.lib(LibEvent::HoldBegin { fingers }),
                        (1, k) if (1..=n).contains(&k) => g.lib(LibEvent::Motion { dx, dy, ux: dx, uy: dy }),
                        (2, k) if (1..=n).contains(&k) => {
                            if k == 1 {
                                g.lib(LibEvent::HoldEnd { cancelled: true });
                            }
                            g.lib(LibEvent::Scroll {
                                source: ScrollSource::Finger,
                                dx: axes.0.then_some(dx),
                                dy: axes.1.then_some(dy),
                                v120_x: None,
                                v120_y: None,
                            });
                        }
                        // The lift: a finger scroll's stop, a 0 on each axis it used.
                        (2, _) if k == n + 1 => g.lib(LibEvent::Scroll {
                            source: ScrollSource::Finger,
                            dx: axes.0.then_some(0.0),
                            dy: axes.1.then_some(0.0),
                            v120_x: None,
                            v120_y: None,
                        }),
                        (3.., k) if (1..=n).contains(&k) => {
                            if k == 1 {
                                g.lib(LibEvent::SwipeBegin { fingers });
                            }
                            g.lib(LibEvent::SwipeUpdate { dx, dy });
                        }
                        (3.., _) if k == n + 1 => g.lib(LibEvent::SwipeEnd { cancelled: false }),
                        _ => {}
                    }
                })
            }
            Step::Click { at, ms } => {
                let ids = self.ids(1);
                let p = [at];
                self.frame(&p, &ids, false);
                self.tick();
                self.frame(&p, &ids, true);
                self.lib(LibEvent::Button { button: Button::Left, pressed: true });
                self.t += ms * 1000;
                self.frame(&p, &ids, false);
                self.lib(LibEvent::Button { button: Button::Left, pressed: false });
                self.tick();
                self.frame(&[], &[], false);
                self.tick();
            }
            Step::Press { fingers, at, ms } => {
                let (ids, p) = (self.ids(fingers), spread(at, fingers, 18.0));
                self.frame(&p, &ids, false);
                self.tick();
                self.frame(&p, &ids, true);
                self.t += ms * 1000;
                self.frame(&p, &ids, false);
                self.tick();
                self.frame(&[], &[], false);
                self.tick();
            }
            Step::Pinch { at, from, to, ms } => {
                let places = |f: f64| spread(at, 2, from + (to - from) * f);
                self.gesture(2, ms, places, |g, k, n, _, _| {
                    if k == 1 {
                        g.lib(LibEvent::PinchBegin { fingers: 2 });
                    }
                    if (1..=n).contains(&k) {
                        let gap = from + (to - from) * (k as f64 / n as f64);
                        g.lib(LibEvent::PinchUpdate { dx: 0.0, dy: 0.0, scale: gap / from, angle: 0.0 });
                    } else if k == n + 1 {
                        g.lib(LibEvent::PinchEnd { cancelled: false });
                    }
                })
            }
        }
    }
}

/// The trace of a script on a pad, its first frame at `start_us`.
pub fn generate(pad: &Pad, start_us: u64, steps: &[Step]) -> Trace {
    let mut g = Gen { pad, header: pad.header(), start: start_us, t: start_us, next_id: 0, lines: Vec::new() };
    for s in steps {
        g.step(s);
    }
    Trace { header: g.header, lines: g.lines }
}

/// The named scripts, for the checks and by hand (`rouge-touchpad-trace
/// synth NAME`).
pub fn named(name: &str) -> Option<Vec<Step>> {
    let mid = (50.0, 30.0);
    Some(match name {
        // The replay's check (T478): a little of everything the compositor
        // takes from a touchpad today.
        "replay-check" => vec![
            Step::Rest { fingers: 2, at: mid, ms: 200 },
            Step::Wait { ms: 200 },
            Step::Stroke { fingers: 2, at: (50.0, 45.0), by: (0.0, -30.0), ms: 250 },
            Step::Wait { ms: 300 },
            Step::Stroke { fingers: 2, at: (50.0, 20.0), by: (0.0, 15.0), ms: 100 },
            Step::Wait { ms: 300 },
            Step::Stroke { fingers: 1, at: (40.0, 30.0), by: (20.0, 5.0), ms: 200 },
            Step::Wait { ms: 200 },
            Step::Tap { fingers: 1, at: mid, ms: 60 },
            Step::Wait { ms: 200 },
            Step::Click { at: mid, ms: 100 },
            Step::Wait { ms: 200 },
            Step::Pinch { at: mid, from: 30.0, to: 50.0, ms: 200 },
            Step::Wait { ms: 100 },
        ],
        // A slow scroll and a fast one, each of 40 mm.
        "scroll-slow-fast" => vec![
            Step::Stroke { fingers: 2, at: (50.0, 50.0), by: (0.0, -40.0), ms: 1000 },
            Step::Wait { ms: 500 },
            Step::Stroke { fingers: 2, at: (50.0, 50.0), by: (0.0, -40.0), ms: 100 },
            Step::Wait { ms: 500 },
        ],
        // What the compositor's join check (T3198) plays to both readers.
        "taps" => (1..=3).flat_map(|fingers| [Step::Tap { fingers, at: mid, ms: 60 }, Step::Wait { ms: 500 }]).collect(),
        "presses" => (1..=3)
            .flat_map(|fingers| [Step::Press { fingers, at: mid, ms: 100 }, Step::Wait { ms: 500 }])
            .chain([Step::Press { fingers: 1, at: (85.0, 57.0), ms: 100 }, Step::Wait { ms: 500 }])
            .collect(),
        "tap-and-drag" => vec![
            Step::Tap { fingers: 1, at: mid, ms: 60 },
            Step::Wait { ms: 100 },
            Step::Stroke { fingers: 1, at: mid, by: (15.0, 5.0), ms: 300 },
            Step::Wait { ms: 600 },
        ],
        "swipes" => vec![
            Step::Stroke { fingers: 3, at: (70.0, 30.0), by: (-40.0, 0.0), ms: 200 },
            Step::Wait { ms: 1200 },
            Step::Stroke { fingers: 3, at: (30.0, 30.0), by: (40.0, 0.0), ms: 200 },
            Step::Wait { ms: 1200 },
        ],
        "pinches" => vec![
            Step::Pinch { at: mid, from: 20.0, to: 50.0, ms: 300 },
            Step::Wait { ms: 400 },
            Step::Pinch { at: mid, from: 50.0, to: 20.0, ms: 300 },
            Step::Wait { ms: 400 },
        ],
        _ => return None,
    })
}

/// The names `named` knows.
pub const NAMES: &[&str] = &["replay-check", "scroll-slow-fast", "taps", "presses", "tap-and-drag", "swipes", "pinches"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read;

    #[test]
    fn every_named_script_makes_a_trace_the_reader_takes() {
        for name in NAMES {
            let t = generate(&Pad::invented(), 1_000_000, &named(name).unwrap());
            let back = read(t.to_text().as_bytes()).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(back, t, "{name}");
            assert!(back.header.invented && back.header.origin == Origin::Generator);
        }
        assert!(named("nothing").is_none());
    }

    #[test]
    fn the_same_script_makes_the_same_bytes() {
        let a = generate(&Pad::invented(), 1_000_000, &named("replay-check").unwrap()).to_text();
        let b = generate(&Pad::invented(), 1_000_000, &named("replay-check").unwrap()).to_text();
        assert_eq!(a, b);
    }

    #[test]
    fn a_stroke_travels_its_length_at_the_report_rate() {
        let pad = Pad::invented();
        let t = generate(&pad, 0, &[Step::Stroke { fingers: 2, at: (50.0, 50.0), by: (0.0, -40.0), ms: 100 }]);
        let frames: Vec<&Frame> = t.lines.iter().filter_map(|l| if let Line::F(f) = l { Some(f) } else { None }).collect();
        // Touch, ten frames 10 ms apart, lift.
        assert_eq!(frames.len(), 12);
        assert!(frames.windows(2).all(|w| w[1].t - w[0].t == 10_000));
        let (first, last) = (&frames[0].c, &frames[10].c);
        assert_eq!((first.len(), first[0].y - last[0].y, first[1].y - last[1].y), (2, 1600, 1600));
        assert_eq!(first[1].x - first[0].x, 18 * 40);
        assert_eq!(frames[0].c.iter().map(|c| c.id).collect::<Vec<_>>(), frames[10].c.iter().map(|c| c.id).collect::<Vec<_>>());
        assert!(frames[11].c.is_empty() && frames[11].n == 0);
        // The stand-in's scroll: 40 mm at 10 units each, then a stop.
        let scroll: Vec<(Option<f64>, Option<f64>)> = t
            .lines
            .iter()
            .filter_map(|l| match l {
                Line::Lib(Lib { ev: LibEvent::Scroll { dx, dy, .. }, .. }) => Some((*dx, *dy)),
                _ => None,
            })
            .collect();
        assert_eq!(scroll.len(), 11);
        let sum: f64 = scroll[..10].iter().map(|s| s.1.unwrap()).sum();
        assert!((sum + 400.0).abs() < 1e-9, "{sum}");
        assert_eq!(scroll[10], (None, Some(0.0)));
        assert!(scroll.iter().all(|s| s.0.is_none()));
    }

    #[test]
    fn ids_are_new_for_each_touch_and_slots_from_zero() {
        let t = generate(&Pad::invented(), 0, &[Step::Tap { fingers: 1, at: (10.0, 10.0), ms: 50 }, Step::Tap { fingers: 3, at: (50.0, 30.0), ms: 50 }]);
        let ids: Vec<Vec<(u32, i32)>> = t
            .lines
            .iter()
            .filter_map(|l| if let Line::F(f) = l { Some(f.c.iter().map(|c| (c.s, c.id)).collect()) } else { None })
            .filter(|v: &Vec<(u32, i32)>| !v.is_empty())
            .collect();
        assert_eq!(ids.first().unwrap(), &vec![(0, 1)]);
        assert_eq!(ids.last().unwrap(), &vec![(0, 2), (1, 3), (2, 4)]);
    }

    #[test]
    fn a_click_holds_the_button_and_the_stand_in_says_so() {
        let t = generate(&Pad::invented(), 0, &[Step::Click { at: (50.0, 30.0), ms: 100 }]);
        let held: Vec<bool> = t.lines.iter().filter_map(|l| if let Line::F(f) = l { Some(!f.btn.is_empty()) } else { None }).collect();
        assert_eq!(held, vec![false, true, false, false]);
        let presses: Vec<(u64, bool)> = t
            .lines
            .iter()
            .filter_map(|l| match l {
                Line::Lib(Lib { t, ev: LibEvent::Button { pressed, .. } }) => Some((*t, *pressed)),
                _ => None,
            })
            .collect();
        assert_eq!(presses, vec![(10_000, true), (110_000, false)]);
    }
}
