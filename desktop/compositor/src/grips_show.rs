//! The grips made visible (T448), for tuning them: with `set_grips`
//! `"show": true` on the control socket, every window's resize regions are
//! tinted where a press would resize it, the edges blue and the corners'
//! diagonal orange. Each pixel is asked of the function that decides
//! (grips.rs, through `Comp::outline` and the window's buttons, which are
//! hit first), so the tint is the rule and not a drawing of it. Off by
//! default and at every start; no picture check turns it on but its own.
//!
//! A window's tint is drawn over the window (its popups included, which
//! take their presses first) and under the windows in front of it, as its
//! grips are. It is made again when the window, its outline, the values or
//! the scale change; along the straight part of an edge one row (or column)
//! of pixels is worked out and repeated, so a window being moved or resized
//! costs a few thousand questions a frame.

use smithay::{
    backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer},
    desktop::Window,
    utils::{Logical, Physical, Point, Rectangle, Transform},
};
use std::collections::HashMap;

use crate::{
    decorations::{Outline, Part},
    grips::Grips,
    screens::ScreenId,
    state::Comp,
};

/// An edge's band: blue at 40%. Premultiplied, as ARGB8888 lies in memory
/// (blue, green, red, alpha).
const EDGE: [u8; 4] = [102, 48, 16, 102];
/// A corner's diagonal: orange at 50%.
const DIAGONAL: [u8; 4] = [0, 70, 128, 128];

/// What a window's tint is made from.
#[derive(Clone, Copy, PartialEq)]
struct Key {
    outline: Outline,
    buttons: [Option<Rectangle<i32, Logical>>; 3],
    grips: Grips,
    /// The scale the scene is composed at (`f64::to_bits`).
    scale: u64,
    /// The output's origin, in points (the pieces are placed from it), less the window's rest
    /// (meet.rs).
    origin: Point<f64, Logical>,
}

/// One window's tint: up to four strips along its edges, each in the
/// pass's pixels from the output's origin.
pub struct Tint {
    key: Key,
    pub pieces: Vec<(Rectangle<i32, Physical>, MemoryRenderBuffer)>,
}

impl Tint {
    /// Whether it was made for a pass at this scale.
    pub fn at(&self, scale: f64) -> bool {
        self.key.scale == scale.to_bits()
    }
}

/// The tints, by window id (state.rs, `win_id`).
pub type Tints = HashMap<u64, Tint>;

impl Comp {
    /// Before a frame of `screen`, at `scale`: each window's tint made or
    /// kept; none when off.
    pub fn grips_show_prepare(&mut self, screen: ScreenId, scale: f64) {
        if !self.grips_show {
            self.screens[screen].grip_tints.clear();
            return;
        }
        let Some(origin) = self.space.output_geometry(&self.screens[screen].output).map(|g| g.loc) else { return };
        let windows: Vec<Window> = self.windows_shown(screen).cloned().collect();
        let mut seen = Vec::with_capacity(windows.len());
        for w in &windows {
            // (Not while it slides: the tint is made for its place.)
            let Some(outline) = self.outline(w).filter(|_| self.space.slide(w) == Default::default()) else { continue };
            let id = crate::state::win_id(w);
            seen.push(id);
            let key = Key { outline, buttons: self.buttons(w), grips: self.grips, scale: scale.to_bits(), origin: origin.to_f64() - self.space.rest_points(w) };
            if self.screens[screen].grip_tints.get(&id).is_some_and(|t| t.key == key) {
                continue;
            }
            self.screens[screen].grip_tints.insert(id, Tint { key, pieces: pieces(&key) });
        }
        self.screens[screen].grip_tints.retain(|id, _| seen.contains(id));
    }
}

/// The colour of the pixel whose centre is `p`: what a press there does.
fn color(k: &Key, p: Point<f64, Logical>) -> Option<[u8; 4]> {
    let hit = |r: &Rectangle<i32, Logical>| {
        p.x >= r.loc.x as f64 && p.y >= r.loc.y as f64 && p.x < (r.loc.x + r.size.w) as f64 && p.y < (r.loc.y + r.size.h) as f64
    };
    if k.buttons.iter().flatten().any(hit) {
        return None;
    }
    let o = &k.outline;
    match crate::grips::grip(&k.grips, o.rect, o.radius, o.bar, o.resizable, p)? {
        Part::Edges(bits) if bits.count_ones() == 2 => Some(DIAGONAL),
        Part::Edges(_) => Some(EDGE),
        _ => None,
    }
}

/// A window's tint, as buffers.
fn pieces(k: &Key) -> Vec<(Rectangle<i32, Physical>, MemoryRenderBuffer)> {
    strips(k)
        .into_iter()
        .map(|(geo, px)| (geo, MemoryRenderBuffer::from_slice(&px, Fourcc::Argb8888, (geo.size.w, geo.size.h), 1, Transform::Normal, None)))
        .collect()
}

/// The strips of a window's tint, with their pixels: the rows along the
/// top and the bottom edges, then the columns along the left and the right
/// between them, each as deep as any grip can be from its edge; a strip
/// with nothing tinted is left out.
fn strips(k: &Key) -> Vec<(Rectangle<i32, Physical>, Vec<u8>)> {
    let (o, g) = (&k.outline, &k.grips);
    if !o.resizable || o.rect.size.w <= 0 || o.rect.size.h <= 0 {
        return Vec::new();
    }
    let s = f64::from_bits(k.scale);
    let (ox, oy) = (k.origin.x, k.origin.y);
    // The first pixel whose centre is at or past `v` (points).
    let first = |v: f64, o: f64| ((v - o) * s - 0.5).ceil() as i32;
    let (x0, y0) = (o.rect.loc.x as f64, o.rect.loc.y as f64);
    let (x1, y1) = (x0 + o.rect.size.w as f64, y0 + o.rect.size.h as f64);
    let (i0, i1) = (first(x0 - g.out, ox), first(x1 + g.out, ox));
    let (j0, j1) = (first(y0 - g.out, oy), first(y1 + g.out, oy));
    // How far inside an edge a grip can be: its band, or a corner's square
    // (the reach, bounded as grips.rs bounds it), a point to spare.
    let deep = g.inside.max(g.corner_inside).max(g.corner_reach.unwrap_or(0.0)).max(g.corner_min).max(1.25 * o.radius) + 1.0;
    let band = ((g.out + deep) * s).ceil() as i32;
    let top = (j0 + band).min(j1);
    let bottom = (j1 - band).max(top);
    let left = (i0 + band).min(i1);
    let right = (i1 - band).max(left);
    // Along the straight part of an edge, past every corner's square and
    // every button, a row (or column) is the same as its neighbour's.
    let plain = |v: f64, lo: f64, hi: f64, across: bool| {
        v >= lo + deep && v < hi - deep && !k.buttons.iter().flatten().any(|b| {
            let (a, n) = if across { (b.loc.x as f64, b.size.w as f64) } else { (b.loc.y as f64, b.size.h as f64) };
            v >= a - 1.0 && v < a + n + 1.0
        })
    };
    let centre = |i: i32, o: f64| o + (i as f64 + 0.5) / s;
    let strip = |cols: (i32, i32), rows: (i32, i32), along_x: bool| -> Option<(Rectangle<i32, Physical>, Vec<u8>)> {
        let (w, h) = (cols.1 - cols.0, rows.1 - rows.0);
        if w <= 0 || h <= 0 {
            return None;
        }
        let mut px = vec![0u8; (w * h * 4) as usize];
        let mut any = false;
        // The line across the strip last worked out on the straight part.
        let mut kept: Option<Vec<Option<[u8; 4]>>> = None;
        let (n_along, n_across) = if along_x { (w, h) } else { (h, w) };
        for a in 0..n_along {
            let v = if along_x { centre(cols.0 + a, ox) } else { centre(rows.0 + a, oy) };
            let is_plain = if along_x { plain(v, x0, x1, true) } else { plain(v, y0, y1, false) };
            let line: Vec<Option<[u8; 4]>> = match (&kept, is_plain) {
                (Some(l), true) => l.clone(),
                _ => {
                    let l: Vec<_> = (0..n_across)
                        .map(|b| {
                            let p = if along_x { (v, centre(rows.0 + b, oy)) } else { (centre(cols.0 + b, ox), v) };
                            color(k, p.into())
                        })
                        .collect();
                    if is_plain {
                        kept = Some(l.clone());
                    }
                    l
                }
            };
            for (b, c) in line.iter().enumerate() {
                if let Some(c) = c {
                    let (x, y) = if along_x { (a, b as i32) } else { (b as i32, a) };
                    let at = ((y * w + x) * 4) as usize;
                    px[at..at + 4].copy_from_slice(c);
                    any = true;
                }
            }
        }
        any.then(|| (Rectangle::new((cols.0, rows.0).into(), (w, h).into()), px))
    };
    [
        strip((i0, i1), (j0, top), true),
        strip((i0, i1), (bottom, j1), true),
        strip((i0, left), (top, bottom), false),
        strip((right, i1), (top, bottom), false),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(scale: f64, radius: f64) -> Key {
        let rect = Rectangle::new((100, 100).into(), (300, 200).into());
        Key {
            outline: Outline { rect, radius, bar: None, resizable: true },
            buttons: [None; 3],
            grips: Grips::DEFAULT,
            scale: scale.to_bits(),
            origin: (0.0, 0.0).into(),
        }
    }

    /// Every pixel of the strips is what the rule says of its centre, and
    /// no pixel outside them is a grip: at 1, 1.5, 1.75 and 2, with the
    /// straight parts repeated and not asked.
    #[test]
    fn the_tint_is_the_rule() {
        for scale in [1.0, 1.5, 1.75, 2.0] {
            for radius in [18.0, 10.0, 0.0] {
                let k = key(scale, radius);
                let ps = strips(&k);
                assert_eq!(ps.len(), 4, "four strips at {scale}, r {radius}");
                let mut tinted = std::collections::HashMap::new();
                for (geo, px) in &ps {
                    for y in 0..geo.size.h {
                        for x in 0..geo.size.w {
                            let at = ((y * geo.size.w + x) * 4) as usize;
                            let c: [u8; 4] = px[at..at + 4].try_into().unwrap();
                            assert!(tinted.insert((geo.loc.x + x, geo.loc.y + y), c).is_none(), "strips overlap");
                        }
                    }
                }
                // Every pixel round the window, 30 points out and in.
                let lo = ((100.0 - 30.0) * scale) as i32;
                let hi = ((400.0 + 30.0) * scale) as i32;
                for y in lo..hi {
                    for x in lo..hi {
                        let p: Point<f64, Logical> = (((x as f64) + 0.5) / scale, ((y as f64) + 0.5) / scale).into();
                        let want = color(&k, p).unwrap_or([0; 4]);
                        let got = tinted.get(&(x, y)).copied().unwrap_or([0; 4]);
                        assert_eq!(got, want, "pixel {x},{y} at {scale}, r {radius}");
                    }
                }
            }
        }
    }

    /// A maximized window, and a window the size of nothing: no tint.
    #[test]
    fn nothing_to_tint() {
        let mut k = key(1.0, 18.0);
        k.outline.resizable = false;
        assert!(strips(&k).is_empty());
        k.outline.resizable = true;
        k.outline.rect.size = (0, 0).into();
        assert!(strips(&k).is_empty());
    }

    /// A button in the band keeps its press, and so has no tint.
    #[test]
    fn a_button_is_not_tinted() {
        let mut k = key(2.0, 18.0);
        k.grips.inside = 12.0;
        k.buttons[0] = Some(Rectangle::new((200, 105).into(), (14, 14).into()));
        let at = |x: f64, y: f64| color(&k, (x, y).into());
        assert_eq!(at(207.0, 110.0), None, "on the button");
        assert_eq!(at(230.0, 110.0), Some(EDGE), "beside it, 10 inside the top edge");
        assert_eq!(at(102.0, 102.0), Some(DIAGONAL), "the corner");
    }
}
