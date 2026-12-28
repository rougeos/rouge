//! Two windows side by side meet at any scale (T361; docs/proposals/display-scale.md, 6.4).
//!
//! A window's place is a whole number of points. At a scale between two whole numbers its picture
//! begins on the pixel nearest to that place and is its size in pixels, rounded apart, so where one
//! ends is often no pixel that one beside it could begin on: they shared a pixel or left one, and
//! the point that a drag leaves between two (align.rs) was one pixel here and two there.
//!
//! So a window has a rest beside its place (placed.rs): the pixels it is drawn from where its place
//! alone would have it. It is none, but where the window is 0 points from another one's facing edge,
//! or the gap of a drag: then it is what makes that distance the same number of pixels everywhere.
//! One pixel between two; in a row of several, each adds what it is off by.
//!
//! - **One function sets it**, `windows_meet`, before each frame: for each window that has moved,
//!   been shown, or taken another size since the last, or whose screen has another scale. The others
//!   stay as they are, and each meets only those that have their rest: so it is the same whether
//!   two windows moved in one frame or in two.
//! - **It is given on** by `PlacedWindows::rest` (drawing: it goes into `Placed`, which every part of
//!   a window is drawn from) and `rest_points` (the pointer). No client is told, and nothing is
//!   written: a window that comes back meets the one beside it again.
//! - **What it leaves**: a window between two that leave it a pixel too much or too little meets the
//!   one to its left, or above it.

use smithay::{
    desktop::Window,
    utils::{Logical, Physical, Point, Rectangle, Size},
};

use crate::{app_scale::Placed, desktops::DesktopId, mode::Mode, screens::ScreenId, state::Comp};

/// What is kept with a window's place, and what it was worked out for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rest {
    pub px: Point<i32, Physical>,
    pub scale: f64,
    /// Of the window with its frame.
    size: Size<i32, Logical>,
}

impl Rest {
    pub fn points(&self) -> Point<f64, Logical> {
        self.px.to_f64().to_logical(self.scale)
    }
}

/// A window with its frame, where it is kept and where that is drawn, with its rest.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    points: Rectangle<i32, Logical>,
    pixels: Rectangle<i32, Physical>,
    rest: Point<i32, Physical>,
    /// Its rest is not worked out yet.
    is_new: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Axis {
    X,
    Y,
}

impl Axis {
    const fn other(self) -> Axis {
        match self {
            Axis::X => Axis::Y,
            Axis::Y => Axis::X,
        }
    }

    /// Where a rectangle starts and ends.
    fn span<K>(self, r: &Rectangle<i32, K>) -> (i64, i64) {
        let (at, len) = match self {
            Axis::X => (r.loc.x, r.size.w),
            Axis::Y => (r.loc.y, r.size.h),
        };
        (i64::from(at), i64::from(at) + i64::from(len))
    }

    fn part(self, p: &mut Point<i32, Physical>) -> &mut i32 {
        match self {
            Axis::X => &mut p.x,
            Axis::Y => &mut p.y,
        }
    }
}

/// How many pixels further a window is to begin along `axis`, so that it is as many pixels from the
/// one before it as the points between them are, or else from the one after it; nothing where it is
/// beside none. `others`: the front first.
fn rest_on<'a>(axis: Axis, mine: &Drawn, others: impl Iterator<Item = &'a Drawn> + Clone, gap: i32, scale: f64) -> Option<i32> {
    let ((start, end), (from, to)) = (axis.span(&mine.points), axis.span(&mine.pixels));
    let across = axis.other().span(&mine.points);
    let beside = others.filter(|o| {
        let its = axis.other().span(&o.points);
        its.0 < across.1 && across.0 < its.1
    });
    let apart = |points: i64| (points == 0 || points == i64::from(gap)).then(|| (points as f64 * scale).round() as i64);
    let before = beside.clone().find_map(|o| Some(axis.span(&o.pixels).1 + apart(start - axis.span(&o.points).1)? - from));
    let after = || beside.clone().find_map(|o| Some(axis.span(&o.pixels).0 - apart(axis.span(&o.points).0 - end)? - to));
    before.or_else(after).map(|by| by as i32)
}

/// The windows of one desktop, the front first: each new one is given its rest, by those that have
/// theirs. One that is beside such a one goes first; where none is, the furthest to the left (or top)
/// begins where its place has it.
fn settle(all: &mut [Drawn], gap: i32, scale: f64) {
    for axis in [Axis::X, Axis::Y] {
        let mut has_rest: Vec<bool> = all.iter().map(|d| !d.is_new).collect();
        let mut new: Vec<usize> = (0..all.len()).filter(|i| all[*i].is_new).collect();
        new.sort_by_key(|i| axis.span(&all[*i].points).0);
        while !new.is_empty() {
            let settled = all.iter().zip(&has_rest).filter(|(_, has)| **has).map(|(d, _)| d);
            let beside = |(n, i): (usize, &usize)| Some((n, rest_on(axis, &all[*i], settled.clone(), gap, scale)?));
            let (n, by) = new.iter().enumerate().find_map(beside).unwrap_or_default();
            let i = new.remove(n);
            *axis.part(&mut all[i].pixels.loc) += by;
            *axis.part(&mut all[i].rest) += by;
            has_rest[i] = true;
        }
    }
}

impl Comp {
    /// What a window's rest is worked out for: none, where it has none.
    fn rest_is_for(&self, w: &Window) -> Option<(f64, Size<i32, Logical>)> {
        let scale = self.draw_scale(self.window_screen(w));
        (scale.fract() != 0.0 && crate::mode::mode_of(w) == Mode::Normal).then(|| (scale, self.whole_of(w).size))
    }

    /// Before each frame: every window that has none for how it is now is given its rest.
    pub fn windows_meet(&self) {
        let is_known = |w: &Window| self.space.kept_rest(w).map(|r| (r.scale, r.size)) == self.rest_is_for(w);
        if self.windows().all(is_known) {
            return;
        }
        struct Of<'a> {
            window: &'a Window,
            on: (ScreenId, Option<DesktopId>),
            scale: f64,
            drawn: Drawn,
        }
        let mut all: Vec<Of<'_>> = Vec::new();
        for window in self.windows().rev() {
            let Some((scale, _)) = self.rest_is_for(window) else {
                self.space.keep_rest(window, None);
                continue;
            };
            let (is_new, screen, points) = (!is_known(window), self.window_screen(window), self.whole_of(window));
            let rest = self.space.kept_rest(window).filter(|_| !is_new).map_or_else(Point::default, |r| r.px);
            let at = self.space.element_location(window).unwrap_or_default();
            let corner = crate::shape::sane_rect(window.geometry()).loc;
            let p = Placed::new(at, corner, self.output_rect(screen).loc, scale, crate::app_scale::of_window(window), rest);
            let pixels = crate::frames::place(p.anchor_px, p.anchor, points, scale);
            all.push(Of { window, on: (screen, self.space.away(window)), scale, drawn: Drawn { points, pixels, rest, is_new } });
        }
        while let Some((on, scale)) = all.first().map(|o| (o.on, o.scale)) {
            let (here, elsewhere): (Vec<Of<'_>>, Vec<Of<'_>>) = all.into_iter().partition(|o| o.on == on);
            all = elsewhere;
            let mut drawn: Vec<Drawn> = here.iter().map(|o| o.drawn).collect();
            settle(&mut drawn, self.align.gap, scale);
            for (o, d) in here.iter().zip(&drawn).filter(|(_, d)| d.is_new) {
                self.space.keep_rest(o.window, Some(Rest { px: d.rest, scale, size: d.points.size }));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCALES: [f64; 5] = [1.25, 1.5, 1.75, 5.0 / 3.0, 2.25];

    /// Where a window that begins `at` is drawn, moved by `rest`.
    fn drawn(at: (i32, i32), size: (i32, i32), rest: (i32, i32), scale: f64) -> Drawn {
        let p = Placed::new(at.into(), (0, 0).into(), (0, 0).into(), scale, 1.0, rest.into());
        let points = Rectangle::new(at.into(), size.into());
        Drawn { points, pixels: crate::frames::place(p.anchor_px, p.anchor, points, scale), rest: rest.into(), is_new: true }
    }

    /// Two windows, the second beside the first, `gap` points from it: the pixels between them.
    fn between(axis: Axis, first: &Drawn, second: &Drawn) -> i64 {
        axis.span(&second.pixels).0 - axis.span(&first.pixels).1
    }

    #[test]
    fn two_windows_are_as_many_pixels_apart_wherever_they_are() {
        let mut was_off = 0;
        for (scale, gap) in SCALES.into_iter().flat_map(|s| [(s, 0), (s, 1), (s, 3)]) {
            let want = (f64::from(gap) * scale).round() as i64;
            for (at, w) in (-9..9).flat_map(|at| (90..130).map(move |w| (at, w))) {
                for axis in [Axis::X, Axis::Y] {
                    let turned = |x: i32, y: i32| if axis == Axis::X { (x, y) } else { (y, x) };
                    let first = drawn(turned(at, 7), turned(w, 50), (0, 0), scale);
                    let beside = |rest| drawn(turned(at + w + gap, 11), turned(77, 50), turned(rest, 0), scale);
                    let rest = rest_on(axis, &beside(0), [first].iter(), gap, scale).unwrap();
                    assert!(rest.abs() <= 1, "{rest} at {at}, {w} wide, at {scale}");
                    assert_eq!(between(axis, &first, &beside(rest)), want, "at {at}, {w} wide, {gap} apart at {scale}");
                    was_off += i32::from(rest != 0);
                    // The same from the other side: the first is the one that is given its rest.
                    let rest = rest_on(axis, &first, [beside(0)].iter(), gap, scale).unwrap();
                    let first = drawn(turned(at, 7), turned(w, 50), turned(rest, 0), scale);
                    assert_eq!(between(axis, &first, &beside(0)), want, "from the right: at {at}, {w} wide, {gap} apart at {scale}");
                    assert_eq!(rest_on(axis.other(), &first, [beside(0)].iter(), gap, scale), None, "across");
                }
            }
        }
        assert!(was_off > 1000, "their places alone: {was_off} were off");
    }

    #[test]
    fn a_window_that_meets_none_has_no_rest() {
        let first = drawn((1, 1), (101, 61), (0, 0), 1.5);
        for (at, why) in [((104, 1), "two points apart"), ((101, 1), "over it by one"), ((102, 62), "beside its corner"), ((102, 300), "below it")] {
            assert_eq!(rest_on(Axis::X, &drawn(at, (75, 47), (0, 0), 1.5), [first].iter(), 1, 1.5), None, "{why}");
        }
    }

    #[test]
    fn between_two_it_meets_the_one_before_it() {
        let (scale, size) = (1.5, (101, 61));
        let (left, right) = (drawn((1, 1), size, (0, 0), scale), drawn((203, 1), size, (0, 0), scale));
        for others in [[left, right], [right, left]] {
            let rest = rest_on(Axis::X, &drawn((102, 1), size, (0, 0), scale), others.iter(), 0, scale).unwrap();
            let middle = drawn((102, 1), size, (rest, 0), scale);
            assert_eq!((between(Axis::X, &left, &middle), between(Axis::X, &middle, &right)), (0, -1), "{rest}");
        }
    }

    /// One above another above a third: one of them stands alone since before, or none does, and the
    /// others come to it in one frame. No pixel between them.
    #[test]
    fn it_does_not_matter_how_many_moved_since_the_last_frame() {
        for (y, stands) in (0..12).flat_map(|y| [None, Some(0), Some(1), Some(2)].map(|stands| (y, stands))) {
            let mut all = [((9, y), (71, 43)), ((0, y + 43), (101, 61)), ((7, y + 104), (79, 91))].map(|(at, size)| drawn(at, size, (0, 0), 1.25));
            if let Some(i) = stands {
                all[i].is_new = false;
            }
            settle(&mut all, 0, 1.25);
            let found = [between(Axis::Y, &all[0], &all[1]), between(Axis::Y, &all[1], &all[2])];
            assert_eq!(found, [0, 0], "at {y}, {stands:?} stands: {all:?}");
        }
    }
}
