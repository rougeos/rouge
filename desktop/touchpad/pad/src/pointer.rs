//! How far the pointer goes for a finger's travel. Our own curve, a first
//! proposal to be felt.
//!
//! A millimeter of the finger's travel moves the pointer
//!
//! `gain(v) = (SLOW + (FAST - SLOW) * v² / (v² + MIDDLE²)) * setting(s)`
//!
//! points, where `v` is the finger's speed in millimeters a second and `s` the
//! person's speed setting from -1 to 1:
//!
//! `setting(s) = 1 + 2s` for `s >= 0` (up to three times), and
//! `1 / (1 - 2s)` below (down to a third).
//!
//! A slow finger goes `SLOW` points a millimeter, for aiming; a fast one
//! grows toward `FAST`, to cross a screen. It depends on the speed alone, so a
//! stroke keeps its direction at every angle.

/// Points a millimeter of a slow finger: a point takes a quarter millimeter,
/// about the smallest movement a person makes on purpose.
const SLOW: f64 = 4.0;
/// Points a millimeter of a fast one: a laptop's screen in a stroke of some
/// 80 mm (geometry, to be felt).
const FAST: f64 = 20.0;
/// The speed half way between them, millimeters a second: a brisk stroke (our
/// choice, to be felt).
const MIDDLE: f64 = 120.0;

/// Points a millimeter.
pub fn gain(speed: f64, setting: f64) -> f64 {
    let s = if setting.is_finite() { setting.clamp(-1.0, 1.0) } else { 0.0 };
    let set = if s >= 0.0 { 1.0 + 2.0 * s } else { 1.0 / (1.0 - 2.0 * s) };
    let (v, middle) = (speed * speed, MIDDLE * MIDDLE);
    (SLOW + (FAST - SLOW) * v / (v + middle)) * set
}
