//! Where an element that follows a drag is drawn (`follow`, docs/drags.md): the place its
//! declaration gives for the pointer's travel. The backend draws it at the app's latest placement
//! plus `place(now) - place(answered)`; this module is the mapping only, the same for every
//! backend.

use crate::props::{Axis, Follow, Grab, Within};

/// One gesture's geometry at the press, in its parent's points (physical: x from the left).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Geometry {
    /// The element's place (its left and top) in its parent at the press.
    pub start: [f32; 2],
    pub size: [f32; 2],
    /// The parent's size.
    pub parent: [f32; 2],
    /// The pointer at the press, in the parent.
    pub press: [f32; 2],
    /// The parent reads right to left: `within`'s x limits and `stops` are from its right edge.
    pub rtl: bool,
}

impl Geometry {
    /// Whether the press brings the element's center to the pointer: a center grab, pressed
    /// outside the element.
    pub fn center(&self, f: &Follow) -> bool {
        let inside = (0..2).all(|a| self.press[a] >= self.start[a] && self.press[a] <= self.start[a] + self.size[a]);
        f.grab == Grab::Center && !inside
    }
}

/// The place (left, top in the parent) the declaration gives for travel `t` (window points,
/// physical: x toward the right).
pub fn place(f: &Follow, g: &Geometry, t: [f32; 2]) -> [f32; 2] {
    let center = g.center(f);
    let mut p = [0.0f32; 2];
    for a in 0..2 {
        p[a] = if center { g.press[a] + t[a] - g.size[a] / 2.0 } else { g.start[a] + t[a] };
    }
    if f.axes == Axis::Y {
        p[0] = g.start[0];
    }
    if f.axes == Axis::X {
        p[1] = g.start[1];
    }
    // The room the element has: its place's largest value inside the parent.
    let free = [g.parent[0] - g.size[0], g.parent[1] - g.size[1]];
    // From the start edge to physical, along x.
    let phys = |v: f32| if g.rtl { free[0] - v } else { v };
    let mut lim: [[Option<f32>; 2]; 2] = [[None, None], [None, None]];
    match &f.within {
        Some(Within::Named(n)) if n == "parent" => lim = [[Some(0.0), Some(free[0])], [Some(0.0), Some(free[1])]],
        Some(Within::Limits { x, y }) => {
            let x = x.unwrap_or([None, None]);
            lim[0] = if g.rtl { [x[1].map(phys), x[0].map(phys)] } else { x };
            lim[1] = y.unwrap_or([None, None]);
        }
        _ => {}
    }
    for a in 0..2 {
        let moves = if a == 0 { f.axes != Axis::Y } else { f.axes != Axis::X };
        if !moves {
            continue;
        }
        if let Some(s) = f.step.filter(|s| *s > 0.0) {
            // Steps count from the start edge's limit (or the parent's start edge).
            let base = if a == 0 && g.rtl { lim[0][1].unwrap_or(free[0]) } else { lim[a][0].unwrap_or(0.0) };
            p[a] = base + ((p[a] - base) / s).round() * s;
        }
        if let Some(lo) = lim[a][0] {
            p[a] = p[a].max(lo);
        }
        if let Some(hi) = lim[a][1] {
            p[a] = p[a].min(hi);
        }
    }
    if let Some(stops) = f.stops.as_ref().filter(|s| !s.is_empty()) {
        let a = if f.axes == Axis::Y { 1 } else { 0 };
        let to = |s: f32| if a == 0 { phys(s) } else { s };
        p[a] = stops.iter().map(|s| to(*s)).min_by(|x, y| (x - p[a]).abs().total_cmp(&(y - p[a]).abs())).unwrap_or(p[a]);
    }
    p
}
