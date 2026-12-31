//! Two fingers that come in from a touchpad's right edge open the column beside
//! the desktop (edge.rs: Notification Center, T2550), and two moved to the
//! right, anywhere, close it (T2761).
//!
//! The input library says of two fingers only that they scroll, not where they
//! are. The kernel is asked that once, at a scroll's first event (devices.rs,
//! `finger_from_right`), which takes no event from the library. Then the scroll
//! is either the desktop's until the fingers lift, and no app gets any of it,
//! not even its end, or it is an ordinary scroll to its end.
//!
//! - **Open**: the rightmost finger was within `EDGE` of the right edge, and they
//!   go left, mostly sideways. It opens after `GO` of their way, at once. The
//!   compositor tells the column's piece what the key that goes to what waits
//!   tells it with nothing waiting (waiting_key.rs): the piece opens the column.
//! - **Close**: the column is in and they go right, mostly sideways, wherever the
//!   pointer is and wherever on the touchpad they began. Every other way is a
//!   scroll as ever.
//! - **Which way** is the fingers' own, whatever the natural scrolling setting.
//! - **Never**: at the lock or a question for an administrator, with a menu, a
//!   drag or a held button, with a window over the whole screen or a game in
//!   front, or on a dark screen. A touchpad whose range or resolution is not
//!   known has no edge: it only closes. (At sign-in there is no column.)

use smithay::backend::input::AxisSource;

use crate::scroll::Scroll;
use crate::state::Comp;

/// How near the right edge the rightmost finger is as they begin, in millimeters.
const EDGE: f64 = 8.0;
/// The way that opens or closes it, in millimeters.
const GO: f64 = 10.0;
/// The input library's units a millimeter of a finger's scroll (scroll.rs: T369).
const UNITS: f64 = 10.5;
/// Mostly sideways: so many times as far across as up or down.
const ACROSS: f64 = 2.0;

/// The touchpad that a finger's scroll comes from.
pub struct Pad {
    pub device: String,
    /// Natural scrolling is on: the amounts go against the fingers.
    pub is_natural: bool,
    /// For a check, in place of the kernel: how far from the right edge the
    /// rightmost finger is, in millimeters.
    pub said: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    Open,
    Close,
}

/// The finger scroll in progress: its touchpad, and whose it is.
#[derive(Debug)]
pub struct Held {
    device: String,
    whose: Whose,
}

#[derive(Clone, Copy, Debug)]
enum Whose {
    Apps,
    /// The desktop's, with the fingers' way toward `Goal` so far, in millimeters.
    Ours(Goal, f64),
    /// The desktop's, and done.
    Done,
}

/// The fingers' way, in millimeters, right and down, for a scroll's amounts.
fn way(amount: [Option<f64>; 2], is_natural: bool) -> [f64; 2] {
    let sign = if is_natural { -1.0 } else { 1.0 };
    amount.map(|a| sign * a.unwrap_or(0.0) / UNITS)
}

/// What a scroll that begins with the way `by` is for. `from_right`: where the
/// rightmost finger is now, if the touchpad says; `is_in`: the column is in.
fn goal(by: [f64; 2], from_right: Option<f64>, is_in: bool) -> Option<Goal> {
    if by[0].abs() < ACROSS * by[1].abs() || by[0] == 0.0 {
        return None;
    }
    if is_in {
        return (by[0] > 0.0).then_some(Goal::Close);
    }
    // (Where they were as they began: back by the way they have gone.)
    let began = from_right? + by[0];
    (by[0] < 0.0 && began <= EDGE).then_some(Goal::Open)
}

impl Comp {
    /// Whether this scroll is the desktop's, and goes to nothing else.
    pub fn edge_swipe(&mut self, s: &Scroll) -> bool {
        let Some(pad) = s.pad.as_ref().filter(|_| s.source == AxisSource::Finger) else { return false };
        let is_lift = s.amount.iter().flatten().all(|v| *v == 0.0);
        let by = way(s.amount, pad.is_natural);
        let whose = match &self.edge_swipe {
            Some(held) if held.device != pad.device => return false,
            Some(held) => held.whose,
            None if is_lift => return false,
            None => self.edge_swipe_goal(pad, by).map_or(Whose::Apps, |goal| Whose::Ours(goal, 0.0)),
        };
        let whose = match whose {
            Whose::Ours(goal, gone) if !is_lift => {
                let gone = gone + if goal == Goal::Open { -by[0] } else { by[0] };
                if gone >= GO {
                    self.edge_swiped(goal);
                    Whose::Done
                } else {
                    Whose::Ours(goal, gone)
                }
            }
            whose => whose,
        };
        self.edge_swipe = (!is_lift).then(|| Held { device: pad.device.clone(), whose });
        !matches!(whose, Whose::Apps)
    }

    fn edge_swipe_goal(&self, pad: &Pad, by: [f64; 2]) -> Option<Goal> {
        // (A menu, a drag, a held button, the lock: as for a key of the system.)
        // (A held pointer's two fingers are its app's.)
        if !self.takes_system_key() || self.hold.is_held() || self.unused.only_lights || self.game.is_in_front() || !self.edge_can_show() {
            return None;
        }
        goal(by, pad.said.or_else(|| self.backend.finger_from_right(&pad.device)), self.edge_is_wanted())
    }

    fn edge_swiped(&mut self, goal: Goal) {
        match goal {
            // (As by a press beside it: the piece takes it as given back.)
            Goal::Close => self.edge_back(crate::edge::Why::Press),
            Goal::Open => {
                if let Some(i) = self.shell.iter().position(|p| p.area.is_some()) {
                    self.feed_event(i, &serde_json::json!({"waiting": "nothing"}));
                }
            }
        }
    }

    /// A touchpad went away, and its scroll with it.
    pub fn edge_swipe_device_removed(&mut self, device: &str) {
        self.edge_swipe.take_if(|held| held.device == device);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_opens_only_from_the_edge_sideways_and_inward() {
        assert_eq!(goal([-1.0, 0.0], Some(2.0), false), Some(Goal::Open));
        assert_eq!(goal([-1.0, 0.0], Some(40.0), false), None, "inside");
        assert_eq!(goal([1.0, 0.0], Some(2.0), false), None, "outward");
        assert_eq!(goal([-1.0, 0.8], Some(2.0), false), None, "not sideways");
        assert_eq!(goal([0.0, 1.0], Some(2.0), false), None, "down");
        assert_eq!(goal([-1.0, 0.0], None, false), None, "a touchpad that is not known");
        // Counted back by the way gone: 10 mm in now, and it went 3 mm.
        assert_eq!(goal([-3.0, 0.0], Some(10.0), false), Some(Goal::Open));
        assert_eq!(goal([-1.0, 0.0], Some(10.0), false), None);
    }

    #[test]
    fn it_closes_from_wherever_the_fingers_began() {
        assert_eq!(goal([1.0, 0.0], Some(40.0), true), Some(Goal::Close));
        assert_eq!(goal([1.0, 0.0], Some(2.0), true), Some(Goal::Close));
        assert_eq!(goal([1.0, 0.0], None, true), Some(Goal::Close), "a touchpad that is not known");
        assert_eq!(goal([-1.0, 0.0], Some(2.0), true), None, "left");
        assert_eq!(goal([1.0, 0.8], Some(2.0), true), None, "not sideways");
        assert_eq!(goal([0.1, 1.0], Some(2.0), true), None, "down");
        assert_eq!(goal([0.0, -1.0], Some(2.0), true), None, "up");
    }

    #[test]
    fn the_way_is_the_fingers_whatever_the_setting() {
        assert_eq!(way([Some(-10.5), None], false), [-1.0, 0.0]);
        assert_eq!(way([Some(10.5), Some(-21.0)], true), [-1.0, 2.0]);
    }
}
