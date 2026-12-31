//! A swipe of three or four fingers takes a screen's row of desktops along (T629;
//! docs/proposals/several-desktops.md, "How it moves"). Never an app's, whatever has the pointer.
//!
//! **While they are down** the row follows them, and nothing is chosen yet. The first movement says
//! whether it goes sideways; if not, the swipe is nothing here. A swipe goes one desktop at most: past the
//! one beside the desktop that it began at the row resists, as it does past either end. Past the last
//! desktop that has windows there is an empty one, as for the keys.
//!
//! **At the lift** what the speed is worth is added to the way they have gone. More than half a desktop
//! goes to the next one, less comes back. That counts from the desktop that was chosen as they came down,
//! wherever they caught the row, so two quick swipes go two desktops along. From there on it is the same
//! as after a key (row.rs), with the speed of the fingers.
//!
//! **It is over,** and the row goes back, when the input library cancels it, its touchpad goes, or a grab
//! or the lock comes. (The library does so when a fourth finger lands. The swipe that begins then catches
//! the row where the first one left it.) Whatever else moves the row or puts it at rest takes it from the
//! fingers. Fingers that rest on a row on its way hold it.
//!
//! While a button is held there is none, unless what it holds comes along (carried.rs). Up and down do
//! nothing yet.

use smithay::backend::input::InputTime;

use crate::{row::Going, screens::ScreenId, scroll::Speed, spring::Spring, state::Comp};

/// The fingers' way that takes the row one desktop along, in millimeters, whatever the screen's size.
/// (A starting value: only hands can tell.)
const DESKTOP: f64 = 60.0;
/// The speed at the lift counts for this long, in seconds: the design's `--stroke-ahead`.
const AHEAD: f64 = 0.25;
/// The way that says where a swipe goes, in millimeters.
const FIRST: f64 = 2.0;
/// Sideways: so many times as far across as up or down.
const ACROSS: f64 = 2.0;
/// How far the row gives where it resists, in desktops: never this much, and half of it once the fingers
/// have gone `GIVES_HALF` past.
const GIVES: f64 = 0.1;
const GIVES_HALF: f64 = 0.5;

/// The input library's units a millimeter, for a movement without its acceleration: those of a mouse of
/// 1000 dots an inch, whatever the touchpad.
pub const UNITS: f64 = 1000.0 / 25.4;

/// Where a swipe goes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Toward {
    /// Not known: it has gone so far, in millimeters.
    Open([f64; 2]),
    Sideways,
    /// Up or down.
    Elsewhere,
}

/// The fingers on a screen's row.
#[derive(Debug)]
pub struct Swipe {
    /// Their touchpad.
    device: String,
    pub screen: ScreenId,
    stroke: Stroke,
}

/// What they have done.
#[derive(Debug)]
struct Stroke {
    toward: Toward,
    /// Where they had the row as they came down, in desktops, and how far they have taken it since.
    from: f64,
    moved: f64,
    /// Of that, in desktops a second.
    speed: Speed,
}

impl Stroke {
    /// `at`: where the row is; `ends`: the first and the last place it goes to freely.
    fn new(at: f64, ends: [f64; 2]) -> Stroke {
        Stroke { toward: Toward::Open([0.0; 2]), from: pulled(at, ends), moved: 0.0, speed: Speed::default() }
    }

    /// Whether it goes sideways, now that it went on `by` so many millimeters.
    fn goes(&mut self, by: [f64; 2], time: u64) -> bool {
        match self.toward {
            Toward::Open(gone) => {
                let [x, y] = [gone[0] + by[0], gone[1] + by[1]];
                self.toward = if x.hypot(y) < FIRST {
                    Toward::Open([x, y])
                } else if x.abs() >= ACROSS * y.abs() {
                    Toward::Sideways
                } else {
                    Toward::Elsewhere
                };
                // (The row begins to move where it is: the way so far is not made up for.)
                self.speed.add(time, -by[0] / DESKTOP);
            }
            Toward::Sideways => {
                // The row goes with the fingers: to the left, to the next.
                self.moved -= by[0] / DESKTOP;
                self.speed.add(time, -by[0] / DESKTOP);
            }
            Toward::Elsewhere => {}
        }
        self.toward == Toward::Sideways
    }

    /// Where the fingers have the row.
    fn raw(&self) -> f64 {
        self.from + self.moved
    }

    /// The place that the row goes to as they lift, and its speed, in desktops a second. `chosen`: the
    /// desktop that was in sight all along.
    fn lifts(&mut self, time: u64, chosen: f64, ends: [f64; 2]) -> (f64, f64) {
        if self.toward == Toward::Elsewhere {
            return (chosen, 0.0);
        }
        let raw = self.raw();
        let speed = self.speed.add(time, 0.0);
        let speed = if self.toward == Toward::Sideways && (ends[0]..=ends[1]).contains(&raw) { speed } else { 0.0 };
        let reach = self.moved + speed * AHEAD;
        // Enough by itself goes one along, wherever it caught the row.
        let to = if reach.abs() > 0.5 { chosen + reach.signum() } else { (resisted(raw, ends) + speed * AHEAD).round() };
        (to.clamp(ends[0], ends[1]), speed)
    }
}

/// Where the row is drawn when the fingers have it at `raw`: with them between the `ends`.
fn resisted(raw: f64, ends: [f64; 2]) -> f64 {
    let free = raw.clamp(ends[0], ends[1]);
    let over = (raw - free).abs();
    free + (raw - free).signum() * GIVES * over / (over + GIVES_HALF)
}

/// The other way: where the fingers have a row that is drawn at `at`.
fn pulled(at: f64, ends: [f64; 2]) -> f64 {
    let free = at.clamp(ends[0], ends[1]);
    let gives = (at - free).abs().min(GIVES * 0.9);
    free + (at - free).signum() * GIVES_HALF * gives / (GIVES - gives)
}

impl Comp {
    /// The place of the desktop in sight, and the first and the last one that a swipe reaches from it.
    fn reach(&self, screen: ScreenId) -> (f64, [f64; 2]) {
        let row = &self.screens[screen].row;
        let (at, last) = (row.rest(), row.desktops().len() as f64 - 1.0);
        (at, [(at - 1.0).max(0.0), (at + 1.0).min(last)])
    }

    /// Fingers came down on a touchpad, to swipe or to rest. A row on its way stays where it is, under them.
    pub fn swipe_begins(&mut self, device: &str, fingers: u32) {
        self.swipe_ends();
        if !(3..=4).contains(&fingers) || self.input_is_taken() || self.unused.only_lights {
            return;
        }
        // (With a touchpad alone this is the way out of a held pointer: also with a button down.)
        self.hold_leaves();
        if !self.row_is_free() {
            return;
        }
        self.switcher_cancel();
        let screen = self.pointer_screen();
        let at = self.row_held(screen);
        self.swipe = Some(Swipe { device: device.to_owned(), screen, stroke: Stroke::new(at, self.reach(screen).1) });
    }

    /// The swipe in progress, if it is that touchpad's.
    fn swipe_taken(&mut self, device: &str) -> Option<Swipe> {
        self.swipe.take_if(|s| s.device == device).filter(|s| self.screens.has(s.screen))
    }

    /// They moved, in millimeters.
    pub fn swipe_moves(&mut self, device: &str, by: [f64; 2], time: InputTime) {
        let Some(mut swipe) = self.swipe_taken(device) else { return };
        let (screen, was) = (swipe.screen, swipe.stroke.toward);
        if !swipe.stroke.goes(by, time.micros()) {
            self.swipe = Some(swipe);
            return;
        }
        if was != Toward::Sideways {
            self.row_begins();
        }
        // Past the last there is an empty one.
        let (at, ends) = self.reach(screen);
        if swipe.stroke.raw() > ends[1] && ends[1] == at {
            self.empty_past(screen);
        }
        let place = resisted(swipe.stroke.raw(), self.reach(screen).1);
        self.swipe = Some(swipe);
        self.row_follows(screen, place);
    }

    /// They lifted, or do something else now (`is_cancelled`).
    pub fn swipe_lifts(&mut self, device: &str, is_cancelled: bool, time: InputTime) {
        let Some(mut swipe) = self.swipe_taken(device) else { return };
        let (chosen, ends) = self.reach(swipe.screen);
        let (to, speed) = if is_cancelled { (chosen, 0.0) } else { swipe.stroke.lifts(time.micros(), chosen, ends) };
        self.row_let_go(swipe.screen, to as usize, speed);
    }

    /// The swipe in progress, if any, is over, and comes to nothing.
    pub fn swipe_ends(&mut self) {
        if let Some(device) = self.swipe.as_ref().map(|s| s.device.clone()) {
            self.swipe_lifts(&device, true, InputTime::now());
        }
    }

    /// The same for a touchpad that went away.
    pub fn swipe_device_removed(&mut self, device: &str) {
        if self.swipe.as_ref().is_some_and(|s| s.device == device) {
            self.swipe_ends();
        }
    }

    /// The fingers have let go of a row, at that speed in desktops a second, and it goes to its place `to`.
    fn row_let_go(&mut self, screen: ScreenId, to: usize, speed: f64) {
        if !self.screens[screen].row.is_moving() {
            return;
        }
        let (was, pitch, from) = (self.screens[screen].row.place(), self.pitch(screen), self.screens[screen].row.in_sight());
        self.screens[screen].row.way = Some(Spring::at_speed(speed * pitch));
        let to = self.screens[screen].row.desktops().get(to).copied().unwrap_or(from);
        // It followed the fingers; what is left of the way does not travel with reduced motion.
        let going = if self.reduced_motion { Going::AtOnce } else { Going::Seen };
        if to != from {
            match self.go_to_desktop(to, going) {
                Ok(()) => return,
                Err(why) => tracing::debug!("desktop {} is not shown: {why}", to.number()),
            }
        }
        if going == Going::Seen {
            self.row_goes(screen, was, from);
        } else {
            self.row_rests(screen);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENDS: [f64; 2] = [0.0, 2.0];

    /// A stroke of `mm` in `ms`, from a row at `at` whose desktop 1 is in sight, with a report every 8 ms,
    /// and lifted `after` ms later: where it goes.
    fn stroke(at: f64, mm: f64, ms: u64, after: u64) -> f64 {
        let mut s = Stroke::new(at, ENDS);
        let steps = ms / 8;
        // (The first two millimeters say where it goes.)
        s.goes([-FIRST * mm.signum(), 0.0], 1_000_000);
        for n in 1..=steps {
            s.goes([-mm / steps as f64, 0.0], 1_000_000 + n * 8_000);
        }
        s.lifts(1_000_000 + (ms + after) * 1000, 1.0, ENDS).0
    }

    #[test]
    fn a_stroke_goes_one_desktop_at_most_and_a_weak_one_comes_back() {
        // Slow: by the way alone, as its speed is worth little once they have rested.
        assert_eq!([20.0, 29.0, 31.0, 90.0, 300.0].map(|mm| stroke(1.0, mm, 800, 200)), [1.0, 1.0, 2.0, 2.0, 2.0]);
        assert_eq!([-29.0, -31.0, -300.0].map(|mm| stroke(1.0, mm, 800, 200)), [1.0, 0.0, 0.0]);
        // Quick: 15 mm in 80 ms are worth 47 more.
        assert_eq!([stroke(1.0, 15.0, 80, 8), stroke(1.0, 15.0, 80, 150), stroke(1.0, -15.0, 80, 8), stroke(1.0, 5.0, 80, 8)], [2.0, 1.0, 0.0, 1.0]);
    }

    #[test]
    fn a_stroke_that_catches_the_row_counts_from_the_desktop_it_went_to() {
        // On its way from 0 to 1: one more goes to 2, one back to 0, and a touch leaves it where it is nearest.
        assert_eq!([stroke(0.3, 15.0, 80, 8), stroke(0.3, -15.0, 80, 8), stroke(0.3, 0.1, 80, 200), stroke(0.7, 0.1, 80, 200)], [2.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn the_first_movement_says_where_it_goes() {
        let goes = |steps: &[[f64; 2]]| {
            let mut s = Stroke::new(1.0, ENDS);
            steps.iter().map(|by| s.goes(*by, 1_000_000)).collect::<Vec<_>>()
        };
        assert_eq!(goes(&[[1.0, 0.0], [1.0, 0.9], [0.0, 30.0]]), [false, true, true], "sideways to the end");
        assert_eq!(goes(&[[1.0, 1.0], [1.0, 1.0], [30.0, 0.0]]), [false; 3], "nor sideways once it went up");
    }

    #[test]
    fn past_its_reach_the_row_resists_and_is_caught_where_it_is() {
        assert_eq!([0.0, 0.4, 2.0].map(|raw| resisted(raw, ENDS)), [0.0, 0.4, 2.0]);
        let past = [2.1, 2.5, 4.0, 50.0].map(|raw| resisted(raw, ENDS));
        assert!(past.is_sorted() && past[0] < 2.02 && past[1] == 2.0 + GIVES / 2.0 && past[3] < 2.0 + GIVES);
        for raw in [-0.6, 0.0, 1.3, 2.0, 2.4] {
            assert!((pulled(resisted(raw, ENDS), ENDS) - raw).abs() < 1e-9);
        }
    }
}
