//! UI-thread bindings: how a shared value maps onto a bound property.

use crate::props::Bind;

/// Piecewise-linear map of `v` from the binding's input range to its output range, clamped
/// unless the binding extends.
pub fn interpolate(b: &Bind, v: f32) -> f32 {
    let [i0, i1] = b.i;
    let [o0, o1] = b.o;
    let mut t = if (i1 - i0).abs() < f32::EPSILON { 0.0 } else { (v - i0) / (i1 - i0) };
    if !b.extend {
        t = t.clamp(0.0, 1.0)
    }
    o0 + (o1 - o0) * t
}

/// Which rows of a virtual list with rows of height `estimate` are visible at vertical offset
/// `offset` in a viewport of height `viewport`: `(first, last)`, last exclusive and not capped to
/// the row count (a caller reports `last.min(count)`, and compares uncapped ranges).
pub fn visible_rows(offset: f32, viewport: f32, estimate: f32) -> (usize, usize) {
    let first = (offset / estimate).floor().max(0.0) as usize;
    let last = ((offset + viewport) / estimate).ceil() as usize;
    (first, last)
}
