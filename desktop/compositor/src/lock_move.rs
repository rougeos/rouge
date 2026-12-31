//! The move between the desktop and the locked screen (T2220; kit/design/lock-screen.md, section 4, "D, as
//! the owner settled it"): how much of the lock is there, and how the desktop looks meanwhile.
//!
//! - **One number** says how far it is (`Way::at`): 0 is the desktop, 1 the locked screen. It is by the
//!   clock alone, from the moment of the order. No program and no frame is waited for, and lock.rs ends the
//!   move by a timer of the same length.
//! - **The desktop** (`Look`) goes from its own size to `SIZE` of it about its middle, and blurs, as the lock
//!   comes over it; and the same backward. It is the desktop itself: each pass draws its windows as they are
//!   then into one picture, which is what is sized and blurred (render.rs, `moving_gles`). That picture is let
//!   go with the first pass that has nothing but the lock.
//! - **Turned round** on the way (the right password while it locks, an order while it opens) it goes on
//!   from its place, at its speed, by the standard spring (spring.rs).
//! - **With reduced motion** it fades, and nothing moves or blurs. Without a graphics card, and where there is
//!   no memory for the picture, it fades too, in the time of the move.
//! - What is inside the locked screen moves by itself (desktop/apps/lock).

use std::time::Duration;

use smithay::utils::{Buffer, Physical, Rectangle, Size};

use crate::spring::Spring;

/// How long the lock takes to come, and to go.
const LOCKING: f64 = 1.2;
const OPENING: f64 = 1.0;
/// Their curves, as CSS has them: both begin and land softly.
const LOCKS: [f64; 4] = [0.2, 0.0, 0.0, 1.0];
const OPENS: [f64; 4] = [0.5, 0.0, 0.1, 1.0];
/// Turned round, the standard movement's time (kit/docs/motion.md); it is at rest after half as long again.
const TURNED: f64 = 0.4;
/// The fade with reduced motion, eased at both ends.
const REDUCED: f64 = 0.18;
/// The desktop's size under the whole lock, of its own, and its blur there: a standard deviation, in points.
const SIZE: f64 = 0.94;
pub const BLUR: f64 = 8.0;
/// The parts that a spring goes the way in, which counts in points: it is there within a quarter of one.
const PARTS: f64 = 1000.0;

/// Where a CSS curve is at `x` of its time.
fn curve([x1, y1, x2, y2]: [f64; 4], x: f64) -> f64 {
    let at = |a: f64, b: f64, t: f64| 3.0 * a * t * (1.0 - t).powi(2) + 3.0 * b * t * t * (1.0 - t) + t.powi(3);
    // Its time only grows: halved until it is nearer than a screen can show.
    let (mut from, mut to) = (0.0, 1.0);
    for _ in 0..30 {
        let t = (from + to) / 2.0;
        if at(x1, x2, t) < x { from = t } else { to = t }
    }
    if x >= 1.0 { 1.0 } else { at(y1, y2, from) }
}

#[derive(Clone, Copy, Debug)]
enum By {
    /// From one end to the other, on the look's own curve.
    Curve,
    /// From where it was turned round.
    Spring(Spring),
    /// With reduced motion, from there.
    Fade(f64),
}

/// The way to the locked screen, or to the desktop.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    is_locking: bool,
    by: By,
    /// Whether the desktop goes dark under the lock beside being covered by it, as it does where the lock
    /// comes. It does not where the lock goes. (It stays as it is for a way that is turned round, so that
    /// nothing jumps.)
    pub is_dark: bool,
}

impl Way {
    /// From the other end.
    pub fn new(is_locking: bool, is_reduced: bool) -> Way {
        let by = if is_reduced { By::Fade(if is_locking { 0.0 } else { 1.0 }) } else { By::Curve };
        Way { is_locking, by, is_dark: is_locking }
    }

    /// The other way, from where this one is after `t`.
    pub fn turned(self, t: Duration, is_reduced: bool) -> Way {
        const STEP: Duration = Duration::from_millis(1);
        let (at, before) = (self.at(t), self.at(t.saturating_sub(STEP)));
        let is_locking = !self.is_locking;
        let by = if is_reduced {
            By::Fade(at)
        } else {
            let speed = if t < STEP { 0.0 } else { (at - before) / STEP.as_secs_f64() };
            let to = if is_locking { 1.0 } else { 0.0 };
            By::Spring(Spring::new((at - to) * PARTS, TURNED, Some(Spring::at_speed(speed * PARTS))))
        };
        Way { is_locking, by, ..self }
    }

    /// How long it takes. Then it is at its end.
    pub fn length(self) -> Duration {
        Duration::from_secs_f64(match self.by {
            By::Curve if self.is_locking => LOCKING,
            By::Curve => OPENING,
            By::Spring(_) => TURNED * 1.5,
            By::Fade(_) => REDUCED,
        })
    }

    /// How much of the lock is there after `t`, from 0 to 1.
    pub fn at(self, t: Duration) -> f64 {
        let to = if self.is_locking { 1.0 } else { 0.0 };
        if t >= self.length() {
            return to;
        }
        let ran = t.as_secs_f64() / self.length().as_secs_f64();
        match self.by {
            By::Curve if self.is_locking => curve(LOCKS, ran),
            By::Curve => 1.0 - curve(OPENS, ran),
            By::Spring(s) => (to + s.after(t).left / PARTS).clamp(0.0, 1.0),
            By::Fade(from) => from + (to - from) * ran * ran * (3.0 - 2.0 * ran),
        }
    }

    /// Whether the desktop only fades.
    pub fn is_fade(self) -> bool {
        matches!(self.by, By::Fade(_))
    }
}

/// How the desktop looks on the way.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    /// Of its own, about the middle of the screen.
    pub size: f64,
    /// A standard deviation, in points.
    pub blur: f64,
}

impl Look {
    /// With so much of the lock there.
    pub fn at(strength: f64) -> Look {
        Look { size: 1.0 - (1.0 - SIZE) * strength, blur: BLUR * strength }
    }
}

/// What a pass is told of it (render.rs).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Moved {
    pub look: Look,
    /// The check's: there is no memory for the desktop's picture.
    pub is_refused: bool,
}

/// Where a picture of `picture` pixels lies on a screen that `exact` of it covers in the screen's
/// pixels: the whole pixels of the screen that are all its own, and what of it is on them. So it goes
/// evenly, by less than a pixel at a time, and not from one pixel to the next. None: it is on none.
pub fn placed(picture: Size<i32, Buffer>, exact: Rectangle<f64, Physical>, screen: Size<i32, Physical>) -> Option<(Rectangle<f64, Buffer>, Rectangle<i32, Physical>)> {
    // (Its own pixels one for one stay so, whatever a sum is off by.)
    const OFF: f64 = 1e-6;
    let axis = |from: f64, long: f64, texels: i32, most: i32| {
        let (a, b) = ((from - OFF).ceil().max(0.0), (from + long + OFF).floor().min(f64::from(most)));
        let by = f64::from(texels) / long;
        (b > a && by.is_finite()).then_some((a, b - a, ((a - from) * by).max(0.0), (b - a) * by))
    };
    let (x, w, u, uw) = axis(exact.loc.x, exact.size.w, picture.w, screen.w)?;
    let (y, h, v, vh) = axis(exact.loc.y, exact.size.h, picture.h, screen.h)?;
    Some((Rectangle::new((u, v).into(), (uw, vh).into()), Rectangle::new((x as i32, y as i32).into(), (w as i32, h as i32).into())))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_micros(8_333);

    /// Where it is at each refresh, and once more past its end.
    fn steps(way: Way) -> Vec<f64> {
        (0..).map(|i| FRAME * i).take_while(|t| *t < way.length() + FRAME * 2).map(|t| way.at(t)).collect()
    }

    #[test]
    fn it_goes_from_end_to_end_and_only_on() {
        for is_reduced in [false, true] {
            for is_locking in [true, false] {
                let on: Vec<f64> = steps(Way::new(is_locking, is_reduced)).iter().map(|s| if is_locking { *s } else { 1.0 - s }).collect();
                assert_eq!((on[0], *on.last().unwrap()), (0.0, 1.0));
                assert!(on.windows(2).all(|w| w[0] <= w[1]), "{on:?}");
            }
        }
        // The look's own lengths.
        let ms = |is_locking, is_reduced| Way::new(is_locking, is_reduced).length().as_millis();
        assert_eq!([ms(true, false), ms(false, false), ms(true, true)], [1200, 1000, 180]);
    }

    #[test]
    fn its_curves_are_those_of_css() {
        // (Worked out apart from this code.)
        for (of, x, y) in [(LOCKS, 0.1, 0.1562), (LOCKS, 0.25, 0.6072), (LOCKS, 0.8, 0.9849), (OPENS, 0.3, 0.3205), (OPENS, 0.5, 0.807), (OPENS, 0.9, 0.9955)] {
            assert!((curve(of, x) - y).abs() < 1e-3, "{of:?} at {x}: {}", curve(of, x));
        }
        assert_eq!((curve(LOCKS, 0.0), curve(LOCKS, 1.0)), (curve(OPENS, 0.0), curve(OPENS, 1.0)));
    }

    #[test]
    fn turned_round_it_goes_on_from_its_place_at_its_speed() {
        for is_locking in [true, false] {
            for part in 1..20 {
                let first = Way::new(is_locking, false);
                let t = first.length() * part / 20;
                let back = first.turned(t, false);
                let (at, step) = (first.at(t), first.at(t) - first.at(t - FRAME));
                assert!((back.at(Duration::ZERO) - at).abs() < 1e-9, "its place");
                // The first step after is as the last one before, but for what the spring took: at most
                // what it can in a refresh, from the far end.
                let next = back.at(FRAME) - at;
                assert!((next - step).abs() < 0.02, "{is_locking} {part}: {step} then {next}");
                assert_eq!(back.at(back.length()), if is_locking { 0.0 } else { 1.0 });
                // Nothing is left to jump at its end.
                assert!((back.at(back.length() - FRAME) - back.at(back.length())).abs() < 1.0 / 255.0);
                assert_eq!(back.is_dark, is_locking, "as it was");
            }
        }
        let faded = Way::new(true, true).turned(Duration::from_millis(90), true);
        assert!((faded.at(Duration::ZERO) - 0.5).abs() < 1e-9 && faded.at(faded.length()) == 0.0);
    }

    #[test]
    fn the_desktop_comes_from_a_little_smaller_and_blurred() {
        assert_eq!(Look::at(0.0), Look { size: 1.0, blur: 0.0 });
        assert_eq!(Look::at(1.0), Look { size: 0.94, blur: 8.0 });
    }

    #[test]
    fn it_is_placed_by_less_than_a_pixel() {
        let (picture, screen) = (Size::from((1280, 800)), Size::from((1280, 800)));
        let of = |size: f64| Rectangle::<f64, Physical>::new((640.0 * (1.0 - size), 400.0 * (1.0 - size)).into(), (1280.0 * size, 800.0 * size).into());
        // At rest its own pixels, one for one.
        assert_eq!(placed(picture, of(1.0), screen), Some((Rectangle::from_size((1280.0, 800.0).into()), Rectangle::from_size(screen))));
        for i in 0..=600 {
            let size = 0.94 + f64::from(i) / 10_000.0;
            let (shown, at) = placed(picture, of(size), screen).unwrap();
            // Each pixel shows what lies there exactly, and none lies outside of the picture.
            for (u, x) in [(shown.loc.x, at.loc.x), (shown.loc.x + shown.size.w, at.loc.x + at.size.w)] {
                assert!((640.0 + (u - 640.0) * size - f64::from(x)).abs() < 1e-6 && (0.0..=1280.0).contains(&u), "{size}: {u} at {x}");
            }
            assert!(at.size.w <= 1280 && f64::from(at.size.w) > 1280.0 * size - 2.0);
        }
        // Larger than the screen, only what is on it.
        let (shown, at) = placed((100, 100).into(), Rectangle::new((-50.0, -50.0).into(), (200.0, 200.0).into()), (100, 100).into()).unwrap();
        assert_eq!((shown, at), (Rectangle::new((25.0, 25.0).into(), (50.0, 50.0).into()), Rectangle::from_size((100, 100).into())));
        assert_eq!(placed(picture, Rectangle::new((2000.0, 0.0).into(), (10.0, 10.0).into()), screen), None);
    }
}
