//! The path of a minimized window to its place in the dock, and back (T2464; the design is T1941's).
//! to_dock.rs has which window is on it.
//!
//! - **It gets narrow before it gets low, and its path bends.** Everything is on springs with no bounce: the
//!   width on one, the height and the straight path on another. The bend runs to its whole on the first and is
//!   taken back on the second, so that it is nothing at both ends.
//! - **Outward**: to the left for a window on the left of its screen, to the right for one on the right, more
//!   the further out its middle is, and not at all in the middle.
//! - **Sent elsewhere, it goes on from where it is, at the speed it has.** So a window called back turns round,
//!   and the dock may name the place late or move it.

use std::time::Duration;

use smithay::utils::{Logical, Rectangle};

use crate::spring::Spring;

/// A place on a screen, in points from its corner.
pub type Points = Rectangle<f64, Logical>;

/// The durations of the two springs, in seconds. This and the three below are the preview's, by its names.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Springs {
    /// The width, and the end of the bend that leads.
    lead: f64,
    /// The height and the straight path.
    path: f64,
}

const AWAY: Springs = Springs { lead: 0.3, path: 0.4 };
const BACK: Springs = Springs { lead: 0.42, path: 0.32 };

/// How strongly the path of a window at the screen's very edge bends, in points. The two springs are never
/// further apart than 0.155 of it: that is how far the path leaves the straight line.
const STRONGEST: f64 = 800.0;

/// How the path between a window's place and its place in the dock bends, on a screen so wide.
fn bend_of(place: Points, slot: Points, screen_w: f64) -> [f64; 2] {
    let x = place.loc.x + place.size.w / 2.0;
    let (dx, dy) = (slot.loc.x + slot.size.w / 2.0 - x, slot.loc.y + slot.size.h / 2.0 - (place.loc.y + place.size.h / 2.0));
    let side = (2.0 * x / screen_w.max(1.0) - 1.0).clamp(-1.0, 1.0);
    let strength = STRONGEST * side / dx.hypot(dy).max(1.0);
    // At a right angle to the straight line.
    [dy * strength, -dx * strength]
}

/// A number on its way to another.
#[derive(Clone, Copy, Debug)]
struct Value {
    to: f64,
    way: Option<Spring>,
}

impl Value {
    fn still(at: f64) -> Value {
        Value { to: at, way: None }
    }

    fn now(self) -> f64 {
        self.to + self.way.map_or(0.0, |w| w.left)
    }

    fn send(&mut self, to: f64, time: f64) {
        self.way = Some(Spring::new(self.now() - to, time, self.way));
        self.to = to;
    }
}

/// Where a window's body is on its path.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    /// The bend's lead, across and down, and the width.
    lead: [Value; 3],
    /// The middle of its top edge without that, across and down, and the height.
    path: [Value; 3],
}

impl Way {
    /// At `place`, and not on its way.
    pub fn at(place: Points) -> Way {
        Way { lead: [0.0, 0.0, place.size.w].map(Value::still), path: top_of(place).map(Value::still) }
    }

    /// From here to `slot` in the dock, of a window whose place is `place`.
    pub fn away(&mut self, place: Points, slot: Points, screen_w: f64) {
        self.send(slot, bend_of(place, slot, screen_w), AWAY);
    }

    /// From here to its place.
    pub fn back(&mut self, place: Points) {
        self.send(place, [0.0, 0.0], BACK);
    }

    fn send(&mut self, to: Points, [bx, by]: [f64; 2], springs: Springs) {
        let [x, y, h] = top_of(to);
        for (v, to) in self.lead.iter_mut().zip([bx, by, to.size.w]) {
            v.send(to, springs.lead);
        }
        for (v, to) in self.path.iter_mut().zip([x - bx, y - by, h]) {
            v.send(to, springs.path);
        }
    }

    fn each(&self, f: impl Fn(Spring) -> Option<Spring>) -> Way {
        let next = |v: Value| Value { way: v.way.and_then(&f), ..v };
        Way { lead: self.lead.map(next), path: self.path.map(next) }
    }

    /// Its step at the refresh of `now`, `frame` after the last (spring.rs).
    pub fn step(&self, now: u64, frame: Duration) -> Way {
        self.each(|w| w.step(now, frame))
    }

    /// As it is `t` later.
    pub fn after(&self, t: Duration) -> Way {
        self.each(|w| Some(w.after(t)).filter(|w| !w.is_over()))
    }

    /// The body's place now.
    pub fn body(&self) -> Points {
        let ([bx, by, w], [x, y, h]) = (self.lead.map(Value::now), self.path.map(Value::now));
        let (w, h) = (w.max(0.0), h.max(0.0));
        Rectangle::new((bx + x - w / 2.0, by + y).into(), (w, h).into())
    }

    /// Whether it is where it was sent.
    pub fn is_there(&self) -> bool {
        self.lead.iter().chain(&self.path).all(|v| v.way.is_none())
    }
}

/// The middle of its top edge, across and down, and its height.
fn top_of(r: Points) -> [f64; 3] {
    [r.loc.x + r.size.w / 2.0, r.loc.y, r.size.h]
}

/// Where `of`, which lies in `from` or round it, is while `from` is drawn as `to`.
pub fn carried(of: Points, from: Points, to: Points) -> Points {
    let (kx, ky) = (to.size.w / from.size.w.max(1.0), to.size.h / from.size.h.max(1.0));
    Rectangle::new((to.loc.x + (of.loc.x - from.loc.x) * kx, to.loc.y + (of.loc.y - from.loc.y) * ky).into(), (of.size.w * kx, of.size.h * ky).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: f64 = 1440.0;

    fn r(x: f64, y: f64, w: f64, h: f64) -> Points {
        Rectangle::new((x, y).into(), (w, h).into())
    }

    /// The furthest that one of the four numbers is from the other's.
    fn apart(a: Points, b: Points) -> f64 {
        [a.loc.x - b.loc.x, a.loc.y - b.loc.y, a.size.w - b.size.w, a.size.h - b.size.h].into_iter().fold(0.0, |m, d| d.abs().max(m))
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn it_goes_from_its_place_to_the_dock_and_back() {
        let (place, slot) = (r(100.0, 80.0, 800.0, 600.0), r(900.0, 840.0, 48.0, 36.0));
        let mut way = Way::at(place);
        assert!(way.is_there() && way.body() == place);
        way.away(place, slot, W);
        assert!(apart(way.body(), place) < 1e-9 && !way.is_there());
        way = way.after(ms(720));
        assert!(way.is_there() && apart(way.body(), slot) < 1e-9, "{way:?}");
        way.back(place);
        way = way.after(ms(750));
        assert!(way.is_there() && apart(way.body(), place) < 1e-9, "{way:?}");
    }

    #[test]
    fn it_gets_narrow_before_it_gets_low() {
        let (place, slot) = (r(100.0, 80.0, 800.0, 600.0), r(900.0, 840.0, 48.0, 36.0));
        let mut way = Way::at(place);
        way.away(place, slot, W);
        for t in [50, 100, 200, 300] {
            let b = way.after(ms(t)).body();
            let (narrow, low) = ((800.0 - b.size.w) / (800.0 - 48.0), (600.0 - b.size.h) / (600.0 - 36.0));
            assert!(narrow > low + 0.01, "{t}: {b:?}");
        }
    }

    #[test]
    fn the_path_bends_outward_by_where_the_window_stands() {
        let slot = r(700.0, 840.0, 48.0, 36.0);
        // How far it gets from the straight line, to the right.
        let off = |x: f64| {
            let place = r(x, 100.0, 400.0, 300.0);
            let mut way = Way::at(place);
            way.away(place, slot, W);
            let (from, to) = (top_of(place), top_of(slot));
            let beside = (0..60).map(|i| {
                let now = top_of(way.after(ms(i * 10)).body());
                now[0] - from[0] - (now[1] - from[1]) / (to[1] - from[1]) * (to[0] - from[0])
            });
            beside.fold(0.0, |far: f64, d| if d.abs() > far.abs() { d } else { far })
        };
        let (left, less, middle, right) = (off(0.0), off(200.0), off(W / 2.0 - 200.0), off(W - 400.0));
        assert!((-125.0..-95.0).contains(&left) && (95.0..125.0).contains(&right), "{left} {right}");
        assert!(left < less - 20.0 && less < -20.0 && middle.abs() < 0.5, "{less} {middle}");
    }

    #[test]
    fn sent_elsewhere_it_goes_on_as_it_was() {
        let (place, slot) = (r(100.0, 80.0, 800.0, 600.0), r(900.0, 840.0, 48.0, 36.0));
        let mut way = Way::at(place);
        way.away(place, r(700.0, 850.0, 40.0, 30.0), W);
        // How far it goes in a tenth of a millisecond.
        let goes = |w: &Way| {
            let (a, b) = (w.body(), w.after(Duration::from_micros(100)).body());
            [b.loc.x - a.loc.x, b.loc.y - a.loc.y, b.size.w - a.size.w, b.size.h - a.size.h]
        };
        for t in [30, 120, 300] {
            let now = way.after(ms(t));
            for is_back in [false, true] {
                let mut turned = now;
                if is_back { turned.back(place) } else { turned.away(place, slot, W) }
                assert!(apart(turned.body(), now.body()) < 1e-9, "{t}: {turned:?}");
                let (is, was) = (goes(&turned), goes(&now));
                assert!(is.iter().zip(was).all(|(is, was)| (is - was).abs() < 0.02), "{t}: {is:?} {was:?}");
            }
        }
    }

    #[test]
    fn what_is_round_the_body_is_carried_along() {
        let (from, to) = (r(100.0, 100.0, 400.0, 200.0), r(900.0, 800.0, 40.0, 10.0));
        assert_eq!(carried(from, from, to), to);
        assert_eq!(carried(r(60.0, 80.0, 480.0, 240.0), from, to), r(896.0, 799.0, 48.0, 12.0));
    }
}
