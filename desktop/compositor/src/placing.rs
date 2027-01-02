//! Placing windows: where a new one goes, the size one too big is asked to take, and the
//! room a window is told it has.

use std::cell::RefCell;

use smithay::{
    desktop::Window,
    utils::{Logical, Point, Rectangle, Size},
    wayland::compositor::with_states,
    wayland::shell::xdg::{SurfaceCachedState as XdgSurfaceCachedState, ToplevelSurface},
};

use crate::{
    screens::ScreenId,
    state::{Comp, PendingSize, WinData},
};

/// How far in from the place area's edges a new window too big for it is
/// put and fitted (T299), in points.
pub const FIT_MARGIN: i32 = 8;

/// A configure acknowledged: if it carried the fitted size of a window's
/// first place, the pending size goes back to what it was (unless
/// something since asked another size, which stays). If the pending size
/// is no longer the fitted one, there is nothing left to restore.
pub(crate) fn fit_acked(w: &Window, tl: &ToplevelSurface, acked: PendingSize) {
    let Some(d) = w.user_data().get::<RefCell<WinData>>() else { return };
    let Some((fit, before)) = d.borrow().fit else { return };
    let fit = crate::app_scale::ask(tl, fit);
    let pending = tl.with_pending_state(|s| s.size);
    if pending != Some(fit) {
        d.borrow_mut().fit = None;
    } else if acked == Some(fit) {
        tl.with_pending_state(|s| s.size = before);
        let mut d = d.borrow_mut();
        (d.fit, d.drawing) = (None, acked);
    }
}

impl Comp {
    /// Where new windows go on a screen: its usable area, or the whole of it
    /// when the usable area is shorter than a bar and a point (N8 C).
    pub(crate) fn place_area(&self, screen: ScreenId) -> Rectangle<i32, Logical> {
        let u = self.usable_rect(screen);
        if u.size.w < 1 || u.size.h < crate::decorations::BAR + 1 { self.output_rect(screen) } else { u }
    }

    /// A new window's bar height (a server frame's), 0 without one.
    /// The bar it has, or has just been given (decorations.rs places a
    /// window again when it is asked, before its client commits it).
    pub(crate) fn bar_of(window: &Window) -> i32 {
        if window.toplevel().is_some_and(|t| crate::decorations::decorated(t) || crate::decorations::frame_asked(t)) {
            crate::decorations::BAR
        } else {
            0
        }
    }

    /// The size a new window too big for the place area is asked to take
    /// (T299), None when it fits: each side on its own, a side that fits
    /// kept, one that does not the area's less `FIT_MARGIN` at each end
    /// (the bar counted in the height), but never less than the smallest
    /// size its client said it takes.
    pub(crate) fn first_fit(&self, window: &Window) -> Option<Size<i32, Logical>> {
        self.fit_size(window, crate::shape::geometry(window).size)
    }

    /// The smallest size a window's client said it takes
    /// (xdg_toplevel.set_min_size); 0 on a side it said nothing of. The
    /// client's numbers, bounded as its geometry is (`shape::sane_rect`).
    pub(crate) fn smallest_of(window: &Window) -> Size<i32, Logical> {
        let said = window.toplevel().map_or_else(Size::default, |t| {
            with_states(t.wl_surface(), |s| s.cached_state.get::<XdgSurfaceCachedState>().current().min_size)
        });
        crate::shape::sane_rect(Rectangle::new(Point::default(), said)).size
    }

    /// The largest, in the same way (xdg_toplevel.set_max_size).
    pub(crate) fn largest_of(window: &Window) -> Size<i32, Logical> {
        let said = window.toplevel().map_or_else(Size::default, |t| {
            with_states(t.wl_surface(), |s| s.cached_state.get::<XdgSurfaceCachedState>().current().max_size)
        });
        crate::shape::sane_rect(Rectangle::new(Point::default(), said)).size
    }

    /// The size `window`, were it of `size`, is fitted to in the place area
    /// (`first_fit`'s rule), None when it fits. Asked for less than its
    /// smallest size, an app may take that once and go back to its smallest
    /// at its next choice, below the screen (T956); so it is not asked, and
    /// what of it does not fit is past the area's far edge.
    pub(crate) fn fit_size(&self, window: &Window, size: Size<i32, Logical>) -> Option<Size<i32, Logical>> {
        let (bar, min) = (Self::bar_of(window), Self::smallest_of(window));
        let out = self.place_area(self.window_screen(window));
        let fits_w = size.w <= out.size.w;
        let fits_h = size.h.saturating_add(bar) <= out.size.h;
        if fits_w && fits_h {
            return None;
        }
        // Never larger than it is.
        let w = if fits_w { size.w } else { out.size.w.saturating_sub(2 * FIT_MARGIN).max(min.w).min(size.w).max(1) };
        let h = if fits_h { size.h } else { out.size.h.saturating_sub(2 * FIT_MARGIN).saturating_sub(bar).max(min.h).min(size.h).max(1) };
        Some((w, h).into())
    }

    /// Where a new window goes. A dialog: over its window (dialogs.rs,
    /// `place_over`), on no step. Another that fits: centered on the place area,
    /// cascading from there by the first step that no shown window holds (a
    /// window that closes frees its step), its whole frame (bar included)
    /// kept inside the area, never resized for it. One that does not fit:
    /// at the area's top left, `FIT_MARGIN` in where its fitted size leaves
    /// room, on no step. Sums on the client's sizes saturate (N3).
    pub(crate) fn place(&mut self, window: &Window) -> Point<i32, Logical> {
        const STEPS: i32 = 8;
        let step = if self.first_fit(window).is_some() || crate::dialogs::parent_of(window).is_some() {
            None
        } else {
            let taken: Vec<i32> = self
                .windows_in_sight()
                .filter(|w| *w != window)
                .filter_map(|w| w.user_data().get::<RefCell<WinData>>().and_then(|d| d.borrow().step))
                .collect();
            Some((0..STEPS).find(|s| !taken.contains(s)).unwrap_or((taken.len() as i32) % STEPS))
        };
        if let Some(d) = window.user_data().get::<RefCell<WinData>>() {
            d.borrow_mut().step = step;
        }
        self.place_at(window, step)
    }

    /// A window nobody moved or resized, placed again by the same rule (at
    /// its step, if it still fits), with its bar as it is now (scale.rs
    /// after a change of scale, decorations.rs after a change of
    /// decoration). It is not asked for another size.
    pub fn place_again(&mut self, window: &Window) -> Point<i32, Logical> {
        let step = window.user_data().get::<RefCell<WinData>>().and_then(|d| d.borrow().step);
        let at = match step {
            Some(n) if self.first_fit(window).is_none() => self.place_at(window, Some(n)),
            _ => self.place(window),
        };
        // Its size placed is the one it has, or the fitted size its client
        // was sent and has not drawn yet: the one it is to take, not
        // one counted again now (a decoration asked meanwhile counts the bar
        // that the configure sent did not; B5 of the outside review).
        if let Some(d) = window.user_data().get::<RefCell<WinData>>() {
            let mut d = d.borrow_mut();
            d.placed_size = Some(d.asked().unwrap_or_else(|| crate::shape::geometry(window).size));
        }
        at
    }

    /// The place of a window: on a step of the cascade if it fits, at the
    /// area's top left if it does not (`place`). Its size placed is kept
    /// (the fitted size, when it will be asked for one).
    fn place_at(&mut self, window: &Window, step: Option<i32>) -> Point<i32, Logical> {
        self.place_at_sized(window, step, crate::shape::geometry(window).size)
    }

    /// A window nobody moved, placed again after a change of scale from its
    /// home's size (T361): at its step if that size fits, at the area's top
    /// left with the fitted size if it does not. Its step is kept, so that
    /// it goes back to it when the room allows again.
    pub(crate) fn place_home(&mut self, window: &Window, size: Size<i32, Logical>) -> Point<i32, Logical> {
        let step = window.user_data().get::<RefCell<WinData>>().and_then(|d| d.borrow().step);
        self.place_at_sized(window, step, size)
    }

    /// `place_at` for a window of `size` (the one it has, or its home's).
    fn place_at_sized(&mut self, window: &Window, step: Option<i32>, size: Size<i32, Logical>) -> Point<i32, Logical> {
        let out = self.place_area(self.window_screen(window));
        let bar = Self::bar_of(window);
        let fit = self.fit_size(window, size);
        if let Some(d) = window.user_data().get::<RefCell<WinData>>() {
            d.borrow_mut().placed_size = Some(fit.unwrap_or(size));
        }
        if let Some(at) = self.place_over(window, fit.unwrap_or(size)) {
            return at;
        }
        let n = match (fit, step) {
            (None, Some(n)) => n,
            _ => {
                let fit = fit.unwrap_or(size);
                let mx = if fit.w.saturating_add(2 * FIT_MARGIN) <= out.size.w { FIT_MARGIN } else { 0 };
                let my = if fit.h.saturating_add(bar).saturating_add(2 * FIT_MARGIN) <= out.size.h { FIT_MARGIN } else { 0 };
                let at = (out.loc.x.saturating_add(mx), out.loc.y.saturating_add(my).saturating_add(bar)).into();
                return self.uncovering(window, at, fit);
            }
        };
        // It fits (`first_fit` said so): every sum below stays within the
        // area, so none needs to saturate.
        let x = out.loc.x + (out.size.w - size.w) / 2 + 32 * n;
        let y = out.loc.y + bar + (out.size.h - size.h - bar) / 2 + 32 * n;
        let x = x.min(out.loc.x + out.size.w - size.w);
        let y = y.min(out.loc.y + out.size.h - size.h);
        self.uncovering(window, (x, y).into(), size)
    }

    /// The room a window is told it has (xdg_toplevel.configure_bounds,
    /// sent with its first configure and at a change of scale): the place
    /// area less `FIT_MARGIN` at each end, and less the bar when it asked
    /// for a server frame. It is the size a window too big for the area is
    /// fitted to (`fit_size`), so that one that keeps within its bounds
    /// clears the bar and the dock too (T668).
    pub(crate) fn room_told(&self, tl: &ToplevelSurface) -> Size<i32, Logical> {
        let out = self.place_area(self.surface_screen(tl.wl_surface())).size;
        let bar = if crate::decorations::frame_asked(tl) { crate::decorations::BAR } else { 0 };
        let within = |side: i32| side.saturating_sub(2 * FIT_MARGIN);
        (within(out.w).max(1), within(out.h).saturating_sub(bar).max(1)).into()
    }

    /// A window told its room anew, with its next configure. Never less than
    /// `size`, the one a change of scale leaves it with, which may reach the
    /// area's edges: told less, an app that keeps within its bounds would
    /// shrink at the next configure that asks for no size (T956).
    pub(crate) fn tell_room(&self, window: &Window, size: Size<i32, Logical>) {
        if let Some(tl) = window.toplevel() {
            let room = self.room_told(tl);
            // (In its app's points: app_scale.rs.)
            let own = crate::app_scale::ask_within(tl, (room.w.max(size.w), room.h.max(size.h)).into());
            tl.with_pending_state(|s| s.bounds = Some(own));
        }
    }
}
