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

/// The rows a virtual list of `count` rows tells its app it shows (the `range` event, T471):
/// `(first, last)`, last exclusive, with `first <= last <= count` always. Worked out from the
/// rows' estimate, as [`visible_rows`]. Where the rows are taller than the estimate, a list at
/// its end has an offset past `count` rows of the estimate: it then shows its last rows, so the
/// range is the last rows a viewport holds at the estimate, ending at `count`, never one whose
/// first row is past its last. An empty list's range is `(0, 0)`.
pub fn visible_range(offset: f32, viewport: f32, estimate: f32, count: usize) -> (usize, usize) {
    let (first, last) = visible_rows(offset, viewport, estimate);
    let held = last - first;
    let last = last.min(count);
    (first.min(last.saturating_sub(held)), last)
}

/// How many items of `item_width` stand side by side in a line of `width` points: at least one.
/// The renderer lays the lines out by the same rule; a test in the backend holds the two together.
pub fn columns(width: f32, item_width: f32) -> usize {
    ((width / item_width).floor() as usize).max(1)
}
