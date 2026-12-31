//! A window that opens buries no title bar (T2589).
//!
//! A new window, larger than an earlier one and at its corner, hid it whole: nothing of it was left to press.
//! So each window whose title bar could be pressed before still has a part of it that can, if there is room:
//!
//! - **The smallest step** does it, in the cascade's own unit. Down comes first, up to twice as far as another
//!   way would be: to a side, up, or aslant. The new window stays whole in the area that windows are placed in.
//! - **No room for that:** it stands where it would have.
//! - **One that is being replaced** does not count: its app gave its name to the window that opens, which stands
//!   exactly where it was. (A program shows the next window before it lets the last one go.)
//! - **What it is for:** a window placed by the compositor, and one that borrows or takes again a place that was
//!   kept, such as that of the window closed last. Not one that comes back by itself at a sign-in, and no move of
//!   the person's. The step is not kept as the person's place: that stays the one it was (sessions.rs, `place_now`).
//!   After a restart the window stands where it did, step and all (restore.rs, `restore_stands`).

use smithay::utils::{Logical, Point, Rectangle, Size};

use crate::{
    decorations::BAR,
    state::{Comp, WinData},
};

type Rect = Rectangle<i32, Logical>;

/// The cascade's step.
const STEP: i32 = 32;

/// A window that is there already: its title bar, and all of it with that.
#[derive(Clone, Copy)]
struct Earlier {
    bar: Rect,
    frame: Rect,
}

/// Whether enough of a bar can be pressed: a part a step wide, which is what the cascade leaves of one, and
/// half a bar high, in one of `usable`, that none of `over` lies on. Such a part, if there is one, can be moved up and left until it meets an edge.
fn can_press(bar: Rect, over: &[Rect], usable: &[Rect]) -> bool {
    let part = Size::from((STEP, BAR / 2));
    usable.iter().filter_map(|u| u.intersection(bar)).any(|seen| {
        let xs = std::iter::once(seen.loc.x).chain(over.iter().map(|o| o.loc.x.saturating_add(o.size.w)));
        xs.into_iter().any(|x| {
            let mut ys = std::iter::once(seen.loc.y).chain(over.iter().map(|o| o.loc.y.saturating_add(o.size.h)));
            ys.any(|y| {
                let at = Rectangle::new((x, y).into(), part);
                seen.contains_rect(at) && !over.iter().any(|o| o.overlaps(at))
            })
        })
    })
}

/// How far from `frame` a window that opens goes, so that the windows of `earlier` (bottom to top, all under
/// it) whose bar could be pressed keep that. Nothing if it is fine where it is, or nowhere in `area` is.
fn step_of(frame: Rect, earlier: &[Earlier], area: Rect, usable: &[Rect]) -> Point<i32, Logical> {
    let over = |i: usize| earlier[i + 1..].iter().map(|e| e.frame).collect::<Vec<_>>();
    let kept: Vec<(Rect, Vec<Rect>)> =
        earlier.iter().enumerate().map(|(i, e)| (e.bar, over(i))).filter(|(bar, over)| can_press(*bar, over, usable)).collect();
    let is_fine = |frame: Rect| {
        kept.iter().all(|(bar, over)| {
            let mut over = over.clone();
            over.push(frame);
            can_press(*bar, &over, usable)
        })
    };
    if is_fine(frame) {
        return Point::default();
    }
    const ASIDE: [(i32, i32); 7] = [(1, 0), (-1, 0), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)];
    let fits = |(x, y): (i32, i32), k: i32| {
        let by = Point::from((x * k * STEP, y * k * STEP));
        let there = Rectangle::new(frame.loc + by, frame.size);
        (area.contains_rect(there) && is_fine(there)).then_some(by)
    };
    // (A step down leaves whole bars, and one to a side an end of each, where its buttons are: it counts twice.)
    for cost in 1..=2 * (area.size.w.max(area.size.h) / STEP) {
        let aside = || ASIDE.iter().find_map(|way| (cost % 2 == 0).then(|| fits(*way, cost / 2)).flatten());
        if let Some(by) = fits((0, 1), cost).or_else(aside) {
            return by;
        }
    }
    Point::default()
}

impl Comp {
    /// Where a window of `size` that would stand at `at` goes (the module above). The windows it is judged by are
    /// those under it: all in sight for one that is not shown yet.
    pub(crate) fn uncovering(&self, window: &smithay::desktop::Window, at: Point<i32, Logical>, size: Size<i32, Logical>) -> Point<i32, Logical> {
        let framed = |at: Point<i32, Logical>, size: Size<i32, Logical>, bar: i32| {
            Rectangle::new((at.x, at.y.saturating_sub(bar)).into(), (size.w, size.h.saturating_add(bar)).into())
        };
        let earlier: Vec<Earlier> = self
            .windows_in_sight()
            .take_while(|w| *w != window)
            .filter(|w| crate::sessions::with(w, |s| s.is_replaced) != Some(true))
            .filter_map(|w| {
                let (at, size, bar) = (self.space.element_location(w)?, crate::shape::geometry(w).size, Self::bar_of(w));
                let frame = framed(at, size, bar);
                // (One that draws its frame has its title bar at its top.)
                let high = if bar > 0 { bar } else { BAR.min(size.h) };
                Some(Earlier { bar: Rectangle::new(frame.loc, (size.w, high).into()), frame })
            })
            .collect();
        let usable: Vec<Rect> = self.screens.ids().map(|s| self.usable_rect(s)).collect();
        let area = self.place_area(self.window_screen(window));
        let by = step_of(framed(at, size, Self::bar_of(window)), &earlier, area, &usable);
        if by != Point::default() {
            tracing::info!("window {} steps {},{} aside from {},{}: it would bury a title bar", crate::state::win_id(window), by.x, by.y, at.x, at.y);
        }
        at + by
    }

    /// The same for a window that takes a kept place, and remembers that it stepped aside: at a change of the
    /// room it is placed from that place again, and steps aside again (scale.rs).
    pub(crate) fn uncovering_kept(&self, window: &smithay::desktop::Window, at: Point<i32, Logical>) -> Point<i32, Logical> {
        let Some(data) = window.user_data().get::<std::cell::RefCell<WinData>>() else { return at };
        let size = data.borrow().asked().unwrap_or_else(|| crate::shape::geometry(window).size);
        let to = self.uncovering(window, at, size);
        data.borrow_mut().is_aside = to != at;
        to
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rectangle::new((x, y).into(), (w, h).into())
    }

    /// One with its own bar.
    fn window(frame: Rect) -> Earlier {
        Earlier { bar: rect(frame.loc.x, frame.loc.y, frame.size.w, BAR), frame }
    }

    fn step(new: Rect, earlier: &[Rect], area: Rect) -> (i32, i32) {
        step_of(new, &earlier.iter().map(|r| window(*r)).collect::<Vec<_>>(), area, &[area]).into()
    }

    fn screen() -> Rect {
        rect(0, 30, 2560, 1350)
    }

    #[test]
    fn a_larger_window_at_the_same_corner_steps_down() {
        assert_eq!(step(rect(822, 405, 980, 600), &[rect(822, 405, 680, 360)], screen()), (0, 32));
        assert_eq!(step(rect(822, 405, 980, 600), &[rect(1900, 700, 400, 300)], screen()), (0, 0), "it is out of the way");
        assert_eq!(step(rect(822, 405, 980, 600), &[rect(700, 405, 680, 360)], screen()), (0, 0), "a part of the bar is free");
    }

    #[test]
    fn every_window_that_could_be_pressed_still_can() {
        let earlier = [rect(822, 405, 680, 360), rect(822, 437, 700, 400)];
        assert_eq!(step(rect(822, 405, 980, 600), &earlier, screen()), (0, 64));
    }

    #[test]
    fn one_that_could_not_be_pressed_asks_nothing() {
        // The first lies wholly under the second already.
        let earlier = [rect(900, 500, 100, 100), rect(890, 490, 300, 300)];
        assert_eq!(step(rect(895, 495, 980, 600), &earlier[..1], screen()), (0, 32));
        assert_eq!(step(rect(600, 100, 100, 100), &earlier, screen()), (0, 0));
    }

    #[test]
    fn with_no_room_below_it_goes_to_a_side_or_up_and_with_none_stays() {
        let area = rect(0, 0, 800, 600);
        assert_eq!(step(rect(100, 0, 600, 600), &[rect(100, 0, 300, 200)], area), (32, 0));
        assert_eq!(step(rect(0, 100, 800, 500), &[rect(0, 560, 300, 40)], area), (0, -32));
        assert_eq!(step(rect(0, 0, 800, 600), &[rect(0, 0, 300, 200)], area), (0, 0));
    }
}
