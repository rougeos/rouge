//! A MEASUREMENT, not to land (T1941, T2390): a window's way to its place in the dock and back, as
//! the page of T1941 has it ("Curved", kit/apps/prototypes/minimize/way.ts), to learn what it costs a
//! frame here. `ROUGE_WAY`: `fade` (as the desktop does today), `under` (the way, under the dock) or
//! `over` (the way, over it). With any of them the bounds on pixels are lifted, each pass is drawn as
//! into the second of two buffers, and what the passes took is noted (`Log`).

use std::{f64::consts::TAU, sync::OnceLock};

use smithay::utils::{Logical, Physical, Point, Rectangle, Size};

type Px = Rectangle<i32, Physical>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Trial {
    Fade,
    Under,
    Over,
}

pub fn trial() -> Option<Trial> {
    static TRIAL: OnceLock<Option<Trial>> = OnceLock::new();
    *TRIAL.get_or_init(|| match std::env::var("ROUGE_WAY").as_deref() {
        Ok("fade") => Some(Trial::Fade),
        Ok("under") => Some(Trial::Under),
        Ok("over") => Some(Trial::Over),
        _ => None,
    })
}

/// The page's springs, in seconds: the width and the bend's lead, and the height and the straight path.
const AWAY: (f64, f64) = (0.3, 0.4);
const BACK: (f64, f64) = (0.42, 0.32);
/// How strongly the path of a window at the screen's edge bends, in points.
const STRONGEST: f64 = 800.0;
/// The place in the dock, in points: from the screen's middle, and up from its lower edge.
const SLOT: (f64, f64, f64) = (140.0, 68.0, 48.0);

/// In points, from the screen's corner.
#[derive(Clone, Copy)]
struct Place {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[derive(Clone, Copy)]
pub struct Way {
    window: Place,
    slot: Place,
    bend: (f64, f64),
    is_back: bool,
}

/// How far a spring with no bounce is, `t` seconds after it began.
fn along(t: f64, duration: f64) -> f64 {
    let w = TAU / duration;
    1.0 - (1.0 + w * t) * (-w * t).exp()
}

impl Way {
    /// For the window whose frame is `body`, on a screen of `screen`; none where only a fade is asked.
    pub fn new(body: Rectangle<i32, Logical>, screen: Rectangle<i32, Logical>, is_back: bool) -> Option<Way> {
        if !matches!(trial(), Some(Trial::Under | Trial::Over)) || body.is_empty() {
            return None;
        }
        let (sw, sh) = (f64::from(screen.size.w), f64::from(screen.size.h));
        let window = Place { x: f64::from(body.loc.x - screen.loc.x), y: f64::from(body.loc.y - screen.loc.y), w: f64::from(body.size.w), h: f64::from(body.size.h) };
        let h = SLOT.2 * window.h / window.w;
        let slot = Place { x: sw / 2.0 + SLOT.0, y: sh - SLOT.1 + (SLOT.2 - h) / 2.0, w: SLOT.2, h };
        let x = window.x + window.w / 2.0;
        let (dx, dy) = (slot.x + slot.w / 2.0 - x, slot.y + slot.h / 2.0 - (window.y + window.h / 2.0));
        let strength = STRONGEST * (2.0 * x / sw - 1.0).clamp(-1.0, 1.0) / dx.hypot(dy).max(1.0);
        Some(Way { window, slot, bend: (dy * strength, -dx * strength), is_back })
    }

    fn at(&self, t: f64) -> Place {
        let (lead, path) = if self.is_back { BACK } else { AWAY };
        let (l, p) = (along(t, lead), along(t, path));
        // (How far it is towards the dock, on each.)
        let (l, p) = if self.is_back { (1.0 - l, 1.0 - p) } else { (l, p) };
        let (a, b) = (self.window, self.slot);
        let mix = |a: f64, b: f64, by: f64| a + (b - a) * by;
        let w = mix(a.w, b.w, l);
        let middle = mix(a.x + a.w / 2.0, b.x + b.w / 2.0, p) + self.bend.0 * (l - p);
        Place { x: middle - w / 2.0, y: mix(a.y, b.y, p) + self.bend.1 * (l - p), w, h: mix(a.h, b.h, p) }
    }

    /// Whether each of its edges is within half a point of its end.
    pub fn is_there(&self, t: f64) -> bool {
        let (now, end) = (self.at(t), if self.is_back { self.window } else { self.slot });
        let near = |a: f64, b: f64| (a - b).abs() <= 0.5;
        near(now.x, end.x) && near(now.y, end.y) && near(now.x + now.w, end.x + end.w) && near(now.y + now.h, end.y + end.h)
    }

    /// Where the picture is drawn that lies at `picture` when the window is at its place, in the pixels
    /// of a pass at `scale`: its shadow's room goes with it.
    pub fn place(&self, picture: Px, t: f64, scale: f64) -> Px {
        let (from, to) = (self.window, self.at(t));
        let x = |v: i32| ((to.x + (f64::from(v) / scale - from.x) * to.w / from.w) * scale).round() as i32;
        let y = |v: i32| ((to.y + (f64::from(v) / scale - from.y) * to.h / from.h) * scale).round() as i32;
        let (x0, y0) = (x(picture.loc.x), y(picture.loc.y));
        let (x1, y1) = (x(picture.loc.x + picture.size.w), y(picture.loc.y + picture.size.h));
        Rectangle::new(Point::from((x0, y0)), Size::from(((x1 - x0).max(1), (y1 - y0).max(1))))
    }
}

/// What the passes took that had a window on its way: when each began, the whole of it, its composing
/// and its drawing (ms), the pixels that changed, and the picture's size as drawn.
#[derive(Default)]
pub struct Log(pub Vec<[f64; 7]>);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_begins_and_ends_where_it_should() {
        let way = |is_back| Way {
            window: Place { x: 100.0, y: 80.0, w: 760.0, h: 480.0 },
            slot: Place { x: 700.0, y: 740.0, w: 48.0, h: 30.0 },
            bend: (90.0, -40.0),
            is_back,
        };
        let picture = Px::new((60, 50).into(), (840, 560).into());
        assert_eq!(way(false).place(picture, 0.0, 1.0), picture);
        assert_eq!(way(true).place(picture, 5.0, 1.0), picture);
        for (is_back, about) in [(false, 0.55..0.75), (true, 0.55..0.8)] {
            assert!(!way(is_back).is_there(0.0));
            let ends = (0..2000).map(|ms| f64::from(ms) / 1000.0).find(|t| way(is_back).is_there(*t)).unwrap();
            assert!(about.contains(&ends), "{ends}");
        }
    }
}
