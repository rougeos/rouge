//! The output's scale (T292; docs/proposals/display-scale.md; D205, D208).
//!
//! - **The default** comes from the screen's density (D208): the step whose
//!   points per inch are nearest to about 125 on a laptop's own panel
//!   (eDP, LVDS, DSI) and about 110 on any other screen. The physical size
//!   is the connector's, which the kernel reads from the EDID. With no size
//!   (a projector, a VM, an EDID that gives an aspect ratio instead), or one
//!   that cannot be a screen's (a density under 50 or over 700 pixels an
//!   inch, or width and height that disagree on the density by more than a
//!   sixth), the default is 1, and the log says why. The steps are whole
//!   numbers in this stage (1, 2, 3); the quarter steps of D208 come with the
//!   scales between 1 and 2.
//! - **Set** at start (`--scale F`, or `auto` for the default) and at run
//!   time through the control socket (`set_scale`). A scale is kept in
//!   120ths (what `wp_fractional_scale_v1` speaks), between `MIN` and `MAX`.
//! - **A change at run time** (`set_scale`) is made whole before the next
//!   frame, so no frame mixes scales: the output's scale (Smithay sends
//!   `wl_output.scale`, the next whole number, and xdg-output's logical
//!   size), every surface's preferred scale (`wl_surface.preferred_buffer_
//!   scale`, the next whole number, and the fractional scale), the cursor,
//!   the layer surfaces laid out again, maximized and fullscreen windows
//!   fitted again, the other windows placed again or kept in reach, the
//!   pointer kept on the same device pixel, toplevels' bounds, popups kept
//!   on the output, and the whole output drawn again. A client's last
//!   buffer is drawn at the new scale until it draws a new one (scaled by
//!   the compositor, smoothed: the renderers' linear filter), so there is
//!   no blank frame.

use smithay::{
    desktop::{PopupKind, Window, layer_map_for_output},
    input::pointer::CursorImageStatus,
    output::Scale,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
    wayland::{
        compositor::{SurfaceData, send_surface_state, with_states},
        fractional_scale::with_fractional_scale,
    },
};

use crate::state::Comp;

/// The scales the compositor takes, in 120ths: from a quarter to eight.
pub const MIN_120: u32 = 30;
pub const MAX_120: u32 = 960;

/// Points per inch the default aims at (D208): a laptop's own panel, and
/// any other screen.
pub const TARGET_INTERNAL: f64 = 125.0;
pub const TARGET_EXTERNAL: f64 = 110.0;

/// The steps the default picks from, in this stage: whole numbers.
const STEPS: [f64; 3] = [1.0, 2.0, 3.0];

/// What the default is made from: the mode's pixels, the physical size in
/// millimetres (None: not known), and whether it is a laptop's own panel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Panel {
    pub px: (i32, i32),
    pub mm: Option<(u32, u32)>,
    pub internal: bool,
}

/// What the default was made from, kept on the output (its user data) for
/// the control socket's `scale`.
pub struct Defaults {
    pub panel: Panel,
    pub default: f64,
    pub why: String,
}

/// The default scale for a panel, and why (for the log and the control
/// socket's `scale`).
pub fn default_for(p: &Panel) -> (f64, String) {
    let Some((wmm, hmm)) = p.mm.filter(|(w, h)| *w > 0 && *h > 0) else {
        return (1.0, "no physical size: 1".into());
    };
    let (wpx, hpx) = (p.px.0.max(1) as f64, p.px.1.max(1) as f64);
    let (win, hin) = (wmm as f64 / 25.4, hmm as f64 / 25.4);
    let (dx, dy) = (wpx / win, hpx / hin);
    if !(50.0..=700.0).contains(&dx) || !(50.0..=700.0).contains(&dy) {
        return (1.0, format!("{wmm}x{hmm} mm gives {dx:.0}x{dy:.0} pixels an inch, not a screen's: 1"));
    }
    if (dx / dy - 1.0).abs() > 1.0 / 6.0 {
        return (1.0, format!("{wmm}x{hmm} mm gives {dx:.0} pixels an inch across and {dy:.0} down: 1"));
    }
    let ppi = (wpx.hypot(hpx)) / win.hypot(hin);
    let target = if p.internal { TARGET_INTERNAL } else { TARGET_EXTERNAL };
    let best = STEPS
        .iter()
        .copied()
        .min_by(|a, b| (ppi / a - target).abs().total_cmp(&(ppi / b - target).abs()))
        .unwrap_or(1.0);
    let kind = if p.internal { "a laptop's panel" } else { "a screen" };
    (best, format!("{wmm}x{hmm} mm, {ppi:.0} pixels an inch, {kind} (about {target:.0} points an inch): {best}"))
}

/// A scale as kept: in 120ths, within bounds; None if it cannot be one.
pub fn to_120(scale: f64) -> Option<u32> {
    if !scale.is_finite() {
        return None;
    }
    let s = (scale * 120.0).round();
    (MIN_120 as f64..=MAX_120 as f64).contains(&s).then_some(s as u32)
}

/// The whole number a client that only knows whole scales is told: the
/// next one up (`wl_output.scale` and `preferred_buffer_scale`).
pub fn whole(scale: f64) -> i32 {
    (scale.ceil() as i32).max(1)
}

/// Every surface the compositor knows of, with its data: windows (shown or
/// waiting for their first buffer, their subsurfaces and popups), layer
/// surfaces and their popups, the cursor's surface.
fn each_surface(c: &Comp, mut f: impl FnMut(&WlSurface, &SurfaceData)) {
    for w in c.space.elements().chain(c.unmapped.iter()) {
        w.with_surfaces(&mut f);
    }
    for l in layer_map_for_output(&c.output).layers() {
        l.with_surfaces(&mut f);
    }
    if let CursorImageStatus::Surface(s) = &c.cursor_status {
        smithay::desktop::utils::with_surfaces_surface_tree(s, &mut f);
    }
}

impl Comp {
    /// The output's scale now.
    pub fn scale(&self) -> f64 {
        self.output.current_scale().fractional_scale()
    }

    /// A surface told the output's scale: its preferred buffer scale (the
    /// next whole number) and its fractional scale. Each is sent only when
    /// it changes, so this is cheap at every commit.
    pub fn tell_scale(&self, surface: &WlSurface, data: &SurfaceData) {
        let scale = self.scale();
        send_surface_state(surface, data, whole(scale), smithay::utils::Transform::Normal);
        with_fractional_scale(data, |fs| fs.set_preferred_scale(scale));
    }

    /// `tell_scale` for one surface.
    pub fn tell_scale_one(&self, surface: &WlSurface) {
        with_states(surface, |data| self.tell_scale(surface, data));
    }

    /// Change the output's scale at run time (the control socket's
    /// `set_scale`). Everything follows before the next frame.
    pub fn set_scale(&mut self, scale: f64) -> Result<f64, String> {
        let s120 = to_120(scale).ok_or_else(|| format!("a scale is between {} and {}", MIN_120 as f64 / 120.0, MAX_120 as f64 / 120.0))?;
        let new = s120 as f64 / 120.0;
        let old = self.scale();
        if (new - old).abs() < f64::EPSILON {
            return Ok(new);
        }
        // The pointer stays on the same device pixel.
        let pointer = self.seat.get_pointer().unwrap();
        let at = pointer.current_location();
        let before = self.output_rect();
        // Which windows are still where the compositor placed them.
        let placed: Vec<(Window, bool)> =
            self.space.elements().map(|w| (w.clone(), self.space.element_location(w).is_some_and(|l| crate::state::placed_at(w) == Some(l)))).collect();

        self.output.change_current_state(None, None, Some(Scale::Fractional(new)), None);
        self.cursor_arrow = crate::cursor::arrow(whole(new));
        tracing::info!("the output's scale: {old} to {new}");

        // The shell's layer surfaces laid out on the new size (each told its
        // new size), then the usable area, maximized and fullscreen windows.
        layer_map_for_output(&self.output).arrange();
        self.layers_changed();

        // The other windows: placed again by the same rule if they are still
        // where they were placed, else kept in reach.
        for (w, untouched) in placed {
            if crate::mode::mode_of(&w) != crate::mode::Mode::Normal {
                continue;
            }
            let Some(loc) = self.space.element_location(&w) else { continue };
            let at = if untouched { self.place_again(&w) } else { self.mode_reach(&w, self.keep_proportion(loc, &w, before)) };
            if at != loc {
                self.space.relocate_element(&w, at);
            }
        }

        // Every toplevel's bounds, popups on the output, every surface's
        // preferred scale.
        let bounds = self.usable_rect().size;
        let windows: Vec<Window> = self.space.elements().chain(self.unmapped.iter()).cloned().collect();
        for w in &windows {
            let Some(tl) = w.toplevel() else { continue };
            tl.with_pending_state(|s| s.bounds = Some(bounds));
            if tl.is_initial_configure_sent() {
                crate::mode::configure(tl, true);
            }
        }
        let mut popups = Vec::new();
        each_surface(self, |s, _| {
            if let Some(PopupKind::Xdg(p)) = self.popups.find_popup(s) {
                popups.push(p);
            }
        });
        for p in popups {
            let before = p.with_pending_state(|s| s.geometry);
            self.unconstrain_popup(&p);
            if p.with_pending_state(|s| s.geometry) != before && p.is_initial_configure_sent() {
                let _ = p.send_configure();
            }
        }
        each_surface(self, |s, d| self.tell_scale(s, d));

        // The pointer on the same device pixel, in the new points; what is
        // under it is told where it is now.
        let out = self.output_rect();
        let p: Point<f64, Logical> = (
            (at.x * old / new).clamp(0.0, (out.size.w - 1).max(0) as f64),
            (at.y * old / new).clamp(0.0, (out.size.h - 1).max(0) as f64),
        )
            .into();
        self.pointer_to(p, smithay::backend::input::InputTime::now());

        // Drawn again in full.
        self.backend.redraw_all();
        self.pointer_moved = true;
        self.schedule_redraw();
        Ok(new)
    }

    /// A moved window's place when the output's size in points changes: its
    /// place kept at the same proportion of the room around it.
    fn keep_proportion(&self, loc: Point<i32, Logical>, w: &Window, before: smithay::utils::Rectangle<i32, Logical>) -> Point<i32, Logical> {
        let out = self.output_rect();
        let size = crate::shape::geometry(w).size;
        let along = |p: i32, o0: i32, l0: i32, o1: i32, l1: i32, s: i32| -> i32 {
            let room0 = (l0 - s) as f64;
            let room1 = (l1 - s) as f64;
            if room0 <= 0.0 || room1 <= 0.0 {
                return o1 + (p - o0);
            }
            o1 + ((p - o0) as f64 * room1 / room0).round() as i32
        };
        Point::from((
            along(loc.x, before.loc.x, before.size.w, out.loc.x, out.size.w, size.w),
            along(loc.y, before.loc.y, before.size.h, out.loc.y, out.size.h, size.h),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel(w: i32, h: i32, mm: (u32, u32), internal: bool) -> Panel {
        Panel { px: (w, h), mm: Some(mm), internal }
    }

    #[test]
    fn defaults_from_density() {
        // A 13.3-inch 2560x1600 laptop panel (about 227 pixels an inch): 2
        // among whole steps (1.75 with the quarter steps of D208).
        assert_eq!(default_for(&panel(2560, 1600, (286, 179), true)).0, 2.0);
        // A 27-inch 4K screen (163): 2 among whole steps (1.5 later).
        assert_eq!(default_for(&panel(3840, 2160, (597, 336), false)).0, 2.0);
        // A 27-inch 5K screen (218): 2.
        assert_eq!(default_for(&panel(5120, 2880, (597, 336), false)).0, 2.0);
        // A 24-inch 1080p screen (92): 1.
        assert_eq!(default_for(&panel(1920, 1080, (531, 299), false)).0, 1.0);
        // A 14-inch 3024x1964 panel (254): 2.
        assert_eq!(default_for(&panel(3024, 1964, (302, 196), true)).0, 2.0);
    }

    #[test]
    fn missing_or_absurd_sizes_give_one() {
        assert_eq!(default_for(&Panel { px: (2560, 1600), mm: None, internal: true }).0, 1.0);
        assert_eq!(default_for(&panel(2560, 1600, (0, 0), true)).0, 1.0);
        assert_eq!(default_for(&panel(2560, 1600, (0, 179), true)).0, 1.0);
        // A projector that says 3 metres: 1.
        assert_eq!(default_for(&panel(1920, 1080, (3000, 1700), false)).0, 1.0);
        // An aspect ratio given as a size (16x9 mm): far too dense.
        assert_eq!(default_for(&panel(1920, 1080, (16, 9), false)).0, 1.0);
        // Width and height that disagree.
        assert_eq!(default_for(&panel(2560, 1600, (286, 90), true)).0, 1.0);
        // Pixels of nothing.
        assert_eq!(default_for(&panel(0, 0, (286, 179), true)).0, 1.0);
    }

    #[test]
    fn scales_in_120ths() {
        assert_eq!(to_120(2.0), Some(240));
        assert_eq!(to_120(1.5), Some(180));
        assert_eq!(to_120(0.0), None);
        assert_eq!(to_120(-1.0), None);
        assert_eq!(to_120(f64::NAN), None);
        assert_eq!(to_120(f64::INFINITY), None);
        assert_eq!(to_120(100.0), None);
        assert_eq!(whole(1.25), 2);
        assert_eq!(whole(2.0), 2);
        assert_eq!(whole(0.5), 1);
    }
}
