//! The glide after the fingers lift from a touchpad (D222): whether a lift
//! glides, how fast it is launched, and where it is at a time. Plain math,
//! with no dependency, so that whoever glides for an app does it alike.
//!
//! The model and its values are the framework's, fitted there on a native
//! Mac list under the owner's hands (kit/docs/scrolling.md, "As a native Mac
//! list" and "When a lift glides"). The tests replay the framework's own
//! recorded cases (kit/tests/data): a value changed on one side only fails
//! the other's.
//!
//! Distances are in points, on two axes (horizontal, vertical); times are in
//! microseconds for events and in seconds along the curve.

/// How much the newest movement counts in the average that launches a glide.
const NEWEST: f64 = 0.2;
/// Movements closer than this are counted with the next.
const TOGETHER_US: u64 = 2_000;
/// A pause longer than this starts the average over.
const PAUSE_US: u64 = 200_000;
/// The fastest launch, points a second.
const FASTEST: f64 = 20_000.0;
/// The fingers still move as they lift: the last movement is at least this
/// fast (points a second), and at most this old.
const LAST_MIN: f64 = 100.0;
const LAST_OLD_US: u64 = 100_000;
/// The slowest launch worth a glide.
const SLOWEST: f64 = 40.0;
/// The glide's length in seconds is this times the cube root of its launch.
const LENGTH: f64 = 0.063;
/// A glide slower than this is over (points a second).
const OVER: f64 = 1.0;

/// The movements of a stroke, while the fingers are down.
#[derive(Clone, Debug, Default)]
pub struct Stroke {
    /// When the last counted movement was made.
    counted: Option<u64>,
    /// What was moved since then.
    since: [f64; 2],
    /// The average velocity, and that of the last counted movement.
    average: Option<[f64; 2]>,
    last: [f64; 2],
}

impl Stroke {
    pub fn new() -> Stroke {
        Stroke::default()
    }

    /// The fingers moved by `d` points at `t`.
    pub fn moved(&mut self, t: u64, d: [f64; 2]) {
        let Some(from) = self.counted.filter(|c| *c <= t) else {
            // The first movement: since when is not known.
            *self = Stroke { counted: Some(t), ..Stroke::default() };
            return;
        };
        self.since = [self.since[0] + d[0], self.since[1] + d[1]];
        let took = t - from;
        if took < TOGETHER_US {
            return;
        }
        let v = self.since.map(|s| s / (took as f64 / 1e6));
        self.average = Some(match self.average {
            Some(a) if took <= PAUSE_US => [0, 1].map(|i| NEWEST * v[i] + (1.0 - NEWEST) * a[i]),
            _ => v,
        });
        self.last = v;
        self.counted = Some(t);
        self.since = [0.0; 2];
    }

    /// The fingers lifted at `t`: the glide, if there is one. The stroke is
    /// over either way.
    pub fn lift(&mut self, t: u64) -> Option<Glide> {
        let stroke = std::mem::take(self);
        let moving = stroke.counted.is_some_and(|c| t.saturating_sub(c) < LAST_OLD_US) && speed(stroke.last) >= LAST_MIN;
        let average = stroke.average.filter(|a| moving && speed(*a) >= SLOWEST)?;
        Some(Glide::launched(average))
    }
}

fn speed(v: [f64; 2]) -> f64 {
    v[0].hypot(v[1])
}

/// A glide: a cubic ease-out, `v(t) = v0 (1 - t/T)³`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    launch: [f64; 2],
    length: f64,
}

impl Glide {
    /// Launched at this velocity (points a second), or at the fastest there
    /// is, in its direction.
    pub fn launched(v: [f64; 2]) -> Glide {
        let s = speed(v);
        let k = if s > FASTEST { FASTEST / s } else { 1.0 };
        Glide { launch: v.map(|c| c * k), length: LENGTH * (s * k).cbrt() }
    }

    pub fn launch(&self) -> [f64; 2] {
        self.launch
    }

    /// What is left of it at `t` seconds: 1 at its launch, 0 at its end.
    fn left(&self, t: f64) -> f64 {
        if self.length > 0.0 { (1.0 - t / self.length).clamp(0.0, 1.0) } else { 0.0 }
    }

    /// How far it has gone `t` seconds after its launch, in points.
    pub fn at(&self, t: f64) -> [f64; 2] {
        let gone = self.length / 4.0 * (1.0 - self.left(t).powi(4));
        self.launch.map(|v| v * gone)
    }

    /// Whether it is over `t` seconds after its launch.
    pub fn is_over(&self, t: f64) -> bool {
        speed(self.launch) * self.left(t).powi(3) < OVER
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn data(name: &str) -> Value {
        let path = format!("{}/../../../kit/tests/data/{name}", env!("CARGO_MANIFEST_DIR"));
        serde_json::from_str(&std::fs::read_to_string(&path).expect(&path)).expect("json")
    }

    /// The glide of a recorded stroke. The recordings' amounts are the
    /// content's travel turned about; only their size matters here.
    fn glide_of(events: &Value) -> Option<Glide> {
        let mut stroke = Stroke::new();
        for e in events.as_array().unwrap() {
            let t = (e["t"].as_f64().unwrap() * 1e6).round() as u64;
            if e["phase"] == 4 {
                return stroke.lift(t);
            }
            stroke.moved(t, [e["dx"].as_f64().unwrap(), e["dy"].as_f64().unwrap()]);
        }
        panic!("no lift in the recording");
    }

    #[test]
    fn a_lift_glides_where_the_native_one_does() {
        let lifts = data("scroll-lifts/lifts.json");
        let (mut stays, mut glides, mut of) = (0, 0, [0, 0]);
        for lift in lifts["lifts"].as_array().unwrap() {
            let far = glide_of(&lift["events"]).map_or(0.0, |g| speed(g.at(f64::MAX)));
            if lift["momentum"].as_bool().unwrap() {
                of[1] += 1;
                glides += usize::from(far > 2.0);
            } else {
                of[0] += 1;
                stays += usize::from(far < 2.0);
            }
        }
        // The framework's own bounds (kit/tests/lib/scroll_lift.py).
        assert!(of == [40, 40] && stays as f64 >= 0.8 * 40.0 && glides as f64 >= 0.9 * 40.0, "stays {stays}, glides {glides} of {of:?}");
    }

    #[test]
    fn a_glide_is_launched_as_a_native_lists() {
        let flicks = data("scroll/native-flicks.json");
        let mut ratios: Vec<f64> = flicks["flicks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| speed(glide_of(&f["events"]).expect("a flick glides").launch()) / f["native"]["v0"].as_f64().unwrap())
            .collect();
        ratios.sort_by(f64::total_cmp);
        let (median, least, most) = (ratios[ratios.len() / 2], ratios[0], ratios[ratios.len() - 1]);
        assert!(ratios.len() == 22 && (0.97..=1.03).contains(&median) && least > 0.8 && most < 1.1, "{median} {least} {most}");
    }

    #[test]
    fn the_curves_length_and_distance() {
        // kit/docs/scrolling.md: 0.63 s and 158 points at 1000, 0.91 s and 682 at 3000.
        for (v, length, far) in [(1000.0, 0.63, 157.5), (3000.0, 0.9086, 681.5)] {
            let g = Glide::launched([0.0, v]);
            assert!((g.length - length).abs() < 0.001 && (g.at(10.0)[1] - far).abs() < 0.5, "{g:?} {:?}", g.at(10.0));
            assert!(!g.is_over(0.0) && g.is_over(g.length) && !g.is_over(g.length * 0.8));
            assert_eq!(g.at(0.0), [0.0, 0.0]);
        }
    }

    #[test]
    fn a_glide_keeps_its_strokes_direction_and_a_limit() {
        let g = Glide::launched([30_000.0, -40_000.0]);
        assert!((g.launch()[0] - 12_000.0).abs() < 1e-6 && (g.launch()[1] + 16_000.0).abs() < 1e-6);
        let [x, y] = g.at(0.3);
        assert!((x / y + 0.75).abs() < 1e-9);
    }

    #[test]
    fn a_stroke_that_stopped_under_the_fingers_does_not_glide() {
        let fast = |s: &mut Stroke| (0..10).for_each(|i| s.moved(i * 10_000, [0.0, 20.0]));
        let mut s = Stroke::new();
        fast(&mut s);
        assert!(s.clone().lift(95_000).is_some());
        assert!(s.clone().lift(300_000).is_none(), "held still before the lift");
        s.moved(100_000, [0.0, 0.5]);
        assert!(s.lift(105_000).is_none(), "slowed to a stop before the lift");
        assert!(Stroke::new().lift(1).is_none());
    }

    #[test]
    fn a_clock_that_goes_back_starts_over() {
        let mut s = Stroke::new();
        s.moved(1_000_000, [0.0, 5.0]);
        s.moved(1_010_000, [0.0, 50.0]);
        s.moved(500_000, [0.0, 50.0]);
        assert!(s.lift(505_000).is_none());
    }
}
