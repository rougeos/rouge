//! The output's scale (T292; docs/proposals/display-scale.md; D205, D208).
//!
//! - **The default** comes from the screen's density (D208): the step whose
//!   points per inch are nearest to about 125 on a laptop's own panel
//!   (eDP, LVDS, DSI) and about 110 on any other screen. The physical size
//!   is the connector's, which the kernel reads from the EDID. With no size
//!   (a projector, a VM, an EDID that gives an aspect ratio instead), or one
//!   that cannot be a screen's (a density under 50 or over 700 pixels an
//!   inch, or width and height that disagree on the density by more than a
//!   sixth, the larger over the smaller), the default is 1, and the log
//!   says why. The steps the default picks from are whole numbers (1, 2,
//!   3), for now: the nudged quarter steps of D208 become its candidates
//!   once the owner has compared the two ways below on a real panel.
//!   One kind of panel starts at an exact size instead (D285; sizes.rs,
//!   `default_size`), with nothing chosen (screen_size.rs).
//! - **Set** at start (`--scale F`, or `auto` for the default) and at run
//!   time through the control socket (`set_scale`). A scale is kept in
//!   120ths (what `wp_fractional_scale_v1` speaks), from a quarter to eight,
//!   checked before it is rounded.
//! - **A change at run time** (`set_scale`), in this order, before the next
//!   frame, so that no frame mixes scales: a move or resize held by the
//!   pointer ends, and popups are dismissed (each would otherwise be
//!   configured again, once a change, without bound); the output's scale
//!   (Smithay sends `wl_output.scale`, the next whole number, and
//!   xdg-output's logical size); every surface told its preferred scale
//!   (`wl_surface.preferred_buffer_scale`, the next whole number, and the
//!   fractional scale), before any configure; the cursor; the layer
//!   surfaces laid out again; toplevels' bounds, then maximized and
//!   fullscreen windows fitted again (one configure each); the other
//!   windows placed again from their home (below); the pointer on the same
//!   device pixel; all of this sent (`send_now`); the whole output drawn
//!   again. A client's last buffer is drawn at the new scale until it draws
//!   a new one (scaled by the compositor, smoothed: the renderers' linear
//!   filter), so there is no blank frame.
//! - **Windows after a change** (T361). Each window has a home: the place
//!   and size it had before a change first fitted it, with the usable area
//!   it was in (a maximized or fullscreen window's: its saved place). At
//!   each change it is fitted from its home, not from what the last change
//!   left: each side on its own keeps the home's length if that fits the
//!   place area, else the area's less `FIT_MARGIN` at each end, but never
//!   less than the smallest size its client said it takes (a new window's
//!   rule, T299, T956), and the compositor asks the window for that size
//!   when it is not the one it has (one configure, with the bounds, which
//!   are then never less than that size). Its place: the cascade's, from
//!   the home's size, if nobody moved it (its step is kept while it does
//!   not fit, so it goes back to it); else the home's place at the same
//!   proportion of the room around it; and then whole inside the area, its
//!   bar included, or from the area's start on a side too long for it, so
//!   that its title bar is in reach (T956). A window the person had hung
//!   over an edge is brought inside too, and is back over it when it is
//!   back home: at the area it was in, its home's place is not touched. So
//!   a window fitted at 1.5 is back at its place and size at 1, and one of
//!   which only a side fits gets that side back. A window is
//!   taken out of a mode the same way, from its home. The home goes when
//!   the person moves or resizes the window (where they put it is its place
//!   from then), when it is unmapped, and when its client takes a size of
//!   its own: once the size asked is acknowledged, a size that is not,
//!   each side, between the one asked and the one it had (a client that
//!   cannot shrink as far still follows). A usable area that changes for
//!   another reason (a reserving piece of the shell, its zone in after the
//!   windows were placed) leaves the homes, and places again, once, a window
//!   nobody moved that is no longer inside it, by the same rule
//!   (`refit_to_usable`); one the person moved stays where they put it, but
//!   for as little as it takes that its top can be pressed
//!   (`Comp::reach_again`), and one still inside gets nothing.
//! - **Who is told.** Windows (shown or waiting for their first buffer,
//!   their subsurfaces and popups), layer surfaces and their popups, the
//!   cursor's surface, and a drag's icon, at a change; a surface when it is
//!   made, at each commit, when it becomes the cursor and when a drag takes
//!   it as its icon. A surface with no role yet is told at its creation and
//!   at its commit, not at a change: what it is told at its first commit
//!   with a role is the scale then.
//! - **Two ways for the scales between whole numbers** (stage 2; the owner
//!   compares them on a real screen, D208 leaves the choice open):
//!   - *Exact* (the proposal's (d) with (e1)): every surface is told the
//!     exact scale (`wp_fractional_scale_v1`, in 120ths) and composed at it;
//!     a client that draws at it is shown one for one; one that knows only
//!     whole scales is told the next whole number and shrunk. Our own
//!     pieces are asked at the exact scale.
//!   - *Shrink* (the proposal's (b1), the macOS way): every surface is told
//!     the next whole number above the scale (2 for any scale between 1 and
//!     2), everything is composed at that number into a picture of its own,
//!     kept between frames with its own damage, and that picture is shrunk
//!     to the screen in one pass with the renderer's linear filter
//!     (render.rs). The pointer is drawn after, at the screen's own
//!     resolution. Only above 1, and only while the picture is within
//!     `SHRINK_MAX_SIDE` pixels a side, the renderer's own limit, and
//!     `SHRINK_MAX_PIXELS` (64 << 20, 67,108,864 pixels, 256 MiB): past
//!     these, `set_scale` and the start refuse the way (the start falls
//!     back to exact and says why). If the picture still cannot be made
//!     when drawing, the way becomes exact for real (`shrink_failed`): the
//!     surfaces are told, `scale` reports it and why, and nothing is tried
//!     again at each frame.
//!   - *Either*: at a whole scale the two are the same. `--scale-way` sets
//!     it at start, `set_scale`'s `way` at run time.
//! - **Nudging** (D208, the proposal's (e1)): a step is moved to the
//!   nearest scale in 120ths, measured from the scale asked and within 8% of
//!   it (the lower of two as near), at which the screen is a whole number of
//!   points each way (`nudge`). `steps` are the 25% steps from 1 to 3 nudged
//!   for the screen; `set_scale` nudges when asked to.
//! - **An exact size** (T2901). `scale` is in 120ths, and some logical sizes
//!   are none: 1440x900 on a 2560x1600 panel is 16/9, which 213/120 misses
//!   (1443x902). So the shrink way can be given the size itself (`set_scale`
//!   with `logical`): the output's scale is then the true ratio (the nearest
//!   double at which the screen comes out as that many points,
//!   `exact_scale`), the picture is the size at the next whole number
//!   (2880x1800) with all of it shown (`sized_plan`: nothing is rounded a
//!   second time), and only a size of the screen's own shape that the plan
//!   can draw is taken. The size asked stays (`WayCell`) until a scale or
//!   another size is. In the exact way, which speaks 120ths, the screen is at
//!   the nearest of them and says so (`way_note`); back in the shrink way it
//!   is the size again. The same if the shrink picture fails, and on a mode
//!   of another shape. What is drawn over the composed picture and is told
//!   its scale in 120ths (the cursor's surface, the locked screen's) is told
//!   the nearest one. The size a person chose is read from their file (screen_size.rs).
//! - **Who can set it.** `scale` and `set_scale` are on the control socket,
//!   which exists only with `--control`: made with mode 0600 in the user's
//!   runtime folder, so any process of the same user (and root) can call
//!   them. A process of the user can so make the compositor lay out again
//!   and draw again as often as it asks; that is accepted, as it can do as
//!   much to its own session by other means. The product session never
//!   passes `--control` (the test image's session does).

use std::cell::{Cell, RefCell};

use smithay::{
    desktop::{PopupKind, PopupManager, Window, layer_map_for_output},
    input::pointer::CursorImageStatus,
    output::{Mode, Output, Scale},
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    utils::{Logical, Point, Rectangle, Size},
    wayland::{
        compositor::{SurfaceData, get_parent, send_surface_state, with_states},
        fractional_scale::with_fractional_scale,
    },
};

use crate::screens::ScreenId;
use crate::state::{Comp, WinData};

/// Where a window goes back to after a change of scale fitted it (the
/// module's notes, "Windows after a change").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Home {
    /// Its place and size, in points, and the usable area it was in.
    pub rect: Rectangle<i32, Logical>,
    pub area: Rectangle<i32, Logical>,
    /// The size it was asked to take at the last change, and the size it
    /// had then.
    pub asked: Size<i32, Logical>,
    pub was: Size<i32, Logical>,
}

impl Home {
    fn at(rect: Rectangle<i32, Logical>, area: Rectangle<i32, Logical>) -> Home {
        Home { rect, area, asked: rect.size, was: rect.size }
    }
}

fn with_home<T>(w: &Window, f: impl FnOnce(&mut Option<Home>) -> T) -> Option<T> {
    w.user_data().get::<RefCell<WinData>>().map(|d| f(&mut d.borrow_mut().home))
}

/// Whether a window of size `now` still follows what it was asked at the
/// last change: each side between the one asked and the one it had.
fn followed(now: Size<i32, Logical>, asked: Size<i32, Logical>, was: Size<i32, Logical>) -> bool {
    let between = |v: i32, a: i32, b: i32| a.min(b) <= v && v <= a.max(b);
    between(now.w, asked.w, was.w) && between(now.h, asked.h, was.h)
}

/// A window's home at a change: the one it has while it follows it (or
/// while the size asked is not drawn yet), else where and how large
/// it is now, in the usable area before the change.
pub(crate) fn home_of(w: &Window, now: Rectangle<i32, Logical>, area: Rectangle<i32, Logical>) -> Home {
    let fresh = Home::at(now, area);
    let Some(d) = w.user_data().get::<RefCell<WinData>>() else { return fresh };
    let d = d.borrow();
    match d.home {
        Some(h) if d.asked().is_some() || followed(now.size, h.asked, h.was) => h,
        _ => fresh,
    }
}

/// The home of a window that is maximized or fullscreen: where it goes back to.
pub(crate) fn home_in_mode(w: &Window) -> Option<Home> {
    with_home(w, |h| *h).flatten().or_else(|| crate::mode::saved_of(w).map(|(r, area)| Home::at(r, area)))
}

/// The size that a window was asked for and has not drawn yet.
pub(crate) fn asked_of(w: &Window) -> Option<Size<i32, Logical>> {
    w.user_data().get::<RefCell<WinData>>().and_then(|d| d.borrow().asked())
}

/// `size` in the bounds that the window's client set.
fn in_bounds(w: &Window, size: Size<i32, Logical>) -> Size<i32, Logical> {
    let (min, max) = (Comp::smallest_of(w), Comp::largest_of(w));
    let within = |v: i32, min: i32, max: i32| if max > 0 { v.min(max) } else { v }.max(min).max(1);
    (within(size.w, min.w, max.w), within(size.h, min.h, max.h)).into()
}

/// The size of a window at its home, before it is fitted: in its client's
/// bounds, unless it has it now and so is of that size by its client's choice.
fn size_at_home(w: &Window, home: &Home, now: Size<i32, Logical>) -> Size<i32, Logical> {
    if home.rect.size == now { now } else { in_bounds(w, home.rect.size) }
}

/// A window of size `now` leaves `Normal`: a home that it does not follow any
/// more is not where it goes back to.
pub(crate) fn home_left(w: &Window, now: Size<i32, Logical>) {
    if let Some(d) = w.user_data().get::<RefCell<WinData>>() {
        let mut d = d.borrow_mut();
        if d.asked().is_none() && d.home.is_some_and(|h| !followed(now, h.asked, h.was)) {
            d.home = None;
        }
    }
}

/// `at` moved as little as it takes for a window of `size`, with a bar of
/// `bar` points above it, to lie whole in `area`; on a side too long for it,
/// from the area's start, so that what is past the area is the far end and
/// never the title bar.
fn whole_inside(at: Point<i32, Logical>, size: Size<i32, Logical>, bar: i32, area: Rectangle<i32, Logical>) -> Point<i32, Logical> {
    let along = |p: i32, start: i32, end: i32, s: i32| p.min(end.saturating_sub(s)).max(start);
    let (x, y, right, bottom) = (area.loc.x, area.loc.y, area.loc.x + area.size.w, area.loc.y + area.size.h);
    (along(at.x, x, right, size.w), along(at.y, y + bar, bottom, size.h)).into()
}

/// The window asked to take `size` (it has `now`), unless it has it and
/// nothing else is asked, or it is already asked: the pending size until a
/// configure carrying it is acknowledged, then the client's choice again
/// (placing.rs, `fit_acked`). A crop left by a restore no longer stands.
pub(crate) fn ask_size(w: &Window, size: Size<i32, Logical>, now: Size<i32, Logical>) {
    let (Some(tl), Some(d)) = (w.toplevel(), w.user_data().get::<RefCell<WinData>>()) else { return };
    let mut d = d.borrow_mut();
    let asked = d.asked();
    if asked == Some(size) || (asked.is_none() && size == now) {
        return;
    }
    crate::mode::crop_clear(w);
    let own = crate::app_scale::ask(tl, size);
    tl.with_pending_state(|s| s.size = Some(own));
    d.fit = Some((size, None));
    d.placed_size = Some(size);
}

/// How a scale between whole numbers is drawn (above).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Way {
    #[default]
    Exact,
    Shrink,
}

impl Way {
    pub fn name(self) -> &'static str {
        match self {
            Way::Exact => "exact",
            Way::Shrink => "shrink",
        }
    }

    pub fn parse(s: &str) -> Option<Way> {
        match s {
            "exact" => Some(Way::Exact),
            "shrink" => Some(Way::Shrink),
            _ => None,
        }
    }
}

/// The largest picture the shrink way composes into: 16384 pixels a side
/// and 64 << 20 pixels (67,108,864, 256 MiB) in all; the renderer's own
/// limit too (`Comp::max_texture`).
pub const SHRINK_MAX_SIDE: i64 = 16384;
pub const SHRINK_MAX_PIXELS: i64 = 64 << 20;

/// The shrink way's picture for a screen: the one calculation that both
/// admits the way (`shrink_refusal`) and draws it (render.rs), so the two
/// never disagree (B1 of the outside review).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShrinkPlan {
    /// The whole scale the picture is composed at: the next one up.
    pub at: i32,
    /// The picture's size in pixels: the screen in points, rounded up, at
    /// `at`.
    pub picture: (i32, i32),
    /// The part of the picture the screen shows, in its pixels: the
    /// screen's pixels × `at` / the scale (not whole numbers in general).
    pub shown: (f64, f64),
    /// The screen in pixels, where `shown` is drawn.
    pub screen: (i32, i32),
}

impl ShrinkPlan {
    /// One that shrinks nothing: a picture of the screen's own `px`, composed at the screen's own scale.
    pub fn same(px: (i32, i32)) -> ShrinkPlan {
        ShrinkPlan { at: 1, picture: px, shown: (px.0.into(), px.1.into()), screen: px }
    }
}

/// The shrink way's plan for a screen of `px` pixels at `scale`, if it is
/// drawn that way (a scale above 1 between whole numbers, a screen with a
/// size) and within the bounds above and `max_side`, whatever `max_side`
/// is (it is lowered to `SHRINK_MAX_SIDE`); None otherwise, and for a scale
/// that is not one (`to_120`: not finite, out of bounds). In whole 120ths.
pub fn shrink_plan(px: (i32, i32), scale: f64, max_side: i64) -> Option<ShrinkPlan> {
    let ticks = to_120(scale)? as i64;
    if ticks <= 120 || ticks % 120 == 0 || px.0 <= 0 || px.1 <= 0 {
        return None;
    }
    let to = (ticks + 119) / 120;
    let side = |p: i32| (p as i64 * 120 + ticks - 1) / ticks * to;
    let (w, h) = (side(px.0), side(px.1));
    let max = max_side.min(SHRINK_MAX_SIDE);
    if !(w <= max && h <= max && w * h <= SHRINK_MAX_PIXELS) {
        return None;
    }
    let shown = |p: i32| (p as i64 * to * 120) as f64 / ticks as f64;
    Some(ShrinkPlan { at: to as i32, picture: (w as i32, h as i32), shown: (shown(px.0), shown(px.1)), screen: px })
}

/// The size of the shrink way's picture (`shrink_plan`), for the tests.
#[cfg(test)]
fn shrink_size(px: (i32, i32), scale: f64, max_side: i64) -> Option<(i32, i32)> {
    shrink_plan(px, scale, max_side).map(|p| p.picture)
}

/// The largest output in points a scale may make, a side: a scale below 1
/// that makes more is refused (A4 of the outside review: at 0.25 a 4K
/// screen is 15360x8640 points, and a maximized window that draws at 1
/// would need a buffer of half a gigabyte). The renderer's limit too, if
/// lower. A scale of 1 or more makes no more points than the screen has
/// pixels, and is never refused for this.
pub const LOGICAL_MAX_SIDE: i64 = 8192;

/// Why `scale` cannot be a screen of `px` pixels' (`LOGICAL_MAX_SIDE`,
/// lowered to `max`), if it cannot.
pub fn logical_refused(px: (i32, i32), scale: f64, max: i64) -> Option<String> {
    let ticks = to_120(scale)? as i64;
    if ticks >= 120 || px.0 <= 0 || px.1 <= 0 {
        return None;
    }
    let max = LOGICAL_MAX_SIDE.min(max.max(1));
    let side = |p: i32| (p as i64 * 120 + ticks - 1) / ticks;
    let (w, h) = (side(px.0), side(px.1));
    (w > max || h > max).then(|| {
        format!("at {scale} this {}x{} screen would be {w}x{h} points, over {max} a side (the bound of {LOGICAL_MAX_SIDE}, or the renderer's limit if lower)", px.0, px.1)
    })
}

/// The scale of a screen of `px` pixels at which it is `size` points, for the shrink way: the true
/// ratio, as the nearest double that does not make the screen a point larger when it is divided
/// by it (the screen's size in points is rounded up: `Space::output_geometry`). Or why the screen
/// cannot be of that size.
pub fn exact_scale(px: (i32, i32), size: (i32, i32)) -> Result<f64, String> {
    let ((pw, ph), (w, h)) = (px, size);
    let asked = format!("{w}x{h} points on this {pw}x{ph} screen");
    if w <= 0 || h <= 0 || pw <= 0 || ph <= 0 {
        return Err(format!("{asked}: a size is two whole numbers above 0"));
    }
    if w > pw || h > ph {
        return Err(format!("{asked}: larger than the screen, which the shrink way does not draw"));
    }
    if pw as i64 * h as i64 != ph as i64 * w as i64 {
        return Err(format!("{asked}: not the screen's shape, the picture would be stretched"));
    }
    let mut scale = pw as f64 / w as f64;
    if scale > MAX_120 as f64 / 120.0 {
        return Err(format!("{asked}: a scale over {}", MAX_120 / 120));
    }
    while (pw as f64 / scale).ceil() > w as f64 || (ph as f64 / scale).ceil() > h as f64 {
        scale = scale.next_up();
    }
    Ok(scale)
}

/// The shrink way's plan for a screen of `px` pixels that is `size` points (of its shape: `exact_scale`):
/// composed at the next whole number, all of the picture shown. None past the bounds of `shrink_plan`.
pub fn sized_plan(px: (i32, i32), size: (i32, i32), max_side: i64) -> Option<ShrinkPlan> {
    exact_scale(px, size).ok()?;
    let at = (px.0 as i64 + size.0 as i64 - 1) / size.0 as i64;
    let (w, h) = (size.0 as i64 * at, size.1 as i64 * at);
    let max = max_side.min(SHRINK_MAX_SIDE);
    (w <= max && h <= max && w * h <= SHRINK_MAX_PIXELS)
        .then_some(ShrinkPlan { at: at as i32, picture: (w as i32, h as i32), shown: (w as f64, h as f64), screen: px })
}

/// The way in force, kept on the output (its user data), and why it is
/// not the one asked, when it is not (the shrink way refused at the start,
/// or failed when drawing). And the exact size in points: the one asked, if
/// one was, and whether the screen is at it (the module's notes).
#[derive(Default)]
pub struct WayCell {
    way: Cell<Way>,
    note: RefCell<Option<String>>,
    asked: Cell<Option<(i32, i32)>>,
    exact: Cell<Option<(i32, i32)>>,
}

impl WayCell {
    pub fn get(&self) -> Way {
        self.way.get()
    }

    pub fn note(&self) -> Option<String> {
        self.note.borrow().clone()
    }

    fn set(&self, way: Way, note: Option<String>) {
        self.way.set(way);
        *self.note.borrow_mut() = note;
    }

    /// The exact size the screen is at (the shrink way's, `sized_plan`).
    pub fn exact(&self) -> Option<(i32, i32)> {
        self.exact.get()
    }
}

/// What a change of a screen is to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Target {
    /// A scale, kept in 120ths: no exact size is asked any more.
    Scale(f64),
    /// An exact size in points.
    Size((i32, i32)),
    /// What was asked stays: the way, or the screen's pixels, change.
    Kept,
}

/// The output's mode in pixels, if it has one of some size.
pub fn mode_px(output: &Output) -> Option<(i32, i32)> {
    output.current_mode().map(|m| (m.size.w, m.size.h)).filter(|(w, h)| *w > 0 && *h > 0)
}

/// The scale nearest `step`, in 120ths and within 8% of it (measured from
/// `step` itself; the lower of two as near), at which a screen of `px`
/// pixels is a whole number of points each way (D208's nudging; the
/// proposal's (e1)); `step` in 120ths when there is none.
pub fn nudge(step: f64, px: (i32, i32)) -> f64 {
    let Some(c) = to_120(step) else { return step };
    let v = step * 120.0;
    let reach = v * 0.08;
    let (w, h) = (px.0.max(1) as u64 * 120, px.1.max(1) as u64 * 120);
    let lo = ((v - reach).ceil() as u32).max(MIN_120);
    let hi = ((v + reach).floor() as u32).min(MAX_120);
    (lo..=hi)
        .filter(|k| w % *k as u64 == 0 && h % *k as u64 == 0)
        .filter(|k| (*k as f64 - v).abs() <= reach)
        .min_by(|a, b| (*a as f64 - v).abs().total_cmp(&(*b as f64 - v).abs()).then(a.cmp(b)))
        .unwrap_or(c) as f64
        / 120.0
}

/// The 25% steps from 1 to 3, each nudged for a screen of `px` pixels:
/// (the step, the scale offered for it).
pub fn steps(px: (i32, i32)) -> Vec<(f64, f64)> {
    (4..=12).map(|q| q as f64 / 4.0).map(|s| (s, nudge(s, px))).collect()
}

/// The scales the compositor takes, in 120ths: from a quarter to eight.
pub const MIN_120: u32 = 30;
pub const MAX_120: u32 = 960;

/// Points per inch the default aims at (D208): a laptop's own panel, and
/// any other screen.
pub const TARGET_INTERNAL: f64 = 125.0;
pub const TARGET_EXTERNAL: f64 = 110.0;

/// The steps the default picks from, for now: whole numbers.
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
    /// An exact size in points that goes before `default`, which is then what is fallen back to
    /// (sizes.rs, `default_size`).
    pub size: Option<(i32, i32)>,
    /// Which monitor it is (displays.rs).
    pub monitor: crate::displays::Identity,
}

/// A screen's pixels an inch, from its pixels and its physical size; or why that is not
/// known: no size, or one that cannot be a screen's.
pub fn density(p: &Panel) -> Result<f64, String> {
    let Some((wmm, hmm)) = p.mm.filter(|(w, h)| *w > 0 && *h > 0) else {
        return Err("no physical size".into());
    };
    let (wpx, hpx) = (p.px.0.max(1) as f64, p.px.1.max(1) as f64);
    let (win, hin) = (wmm as f64 / 25.4, hmm as f64 / 25.4);
    let (dx, dy) = (wpx / win, hpx / hin);
    if !(50.0..=700.0).contains(&dx) || !(50.0..=700.0).contains(&dy) {
        return Err(format!("{wmm}x{hmm} mm gives {dx:.0}x{dy:.0} pixels an inch, not a screen's"));
    }
    if dx.max(dy) / dx.min(dy) - 1.0 > 1.0 / 6.0 {
        return Err(format!("{wmm}x{hmm} mm gives {dx:.0} pixels an inch across and {dy:.0} down"));
    }
    Ok(wpx.hypot(hpx) / win.hypot(hin))
}

/// The default scale for a panel, and why (for the log and the control
/// socket's `scale`).
pub fn default_for(p: &Panel) -> (f64, String) {
    let ppi = match density(p) {
        Ok(ppi) => ppi,
        Err(why) => return (1.0, format!("{why}: 1")),
    };
    let (wmm, hmm) = p.mm.unwrap_or_default();
    let target = if p.internal { TARGET_INTERNAL } else { TARGET_EXTERNAL };
    let best = STEPS
        .iter()
        .copied()
        .min_by(|a, b| (ppi / a - target).abs().total_cmp(&(ppi / b - target).abs()))
        .unwrap_or(1.0);
    let kind = if p.internal { "a laptop's panel" } else { "a screen" };
    (best, format!("{wmm}x{hmm} mm, {ppi:.0} pixels an inch, {kind} (about {target:.0} points an inch): {best}"))
}

/// A scale as kept: in 120ths, within bounds (checked before rounding);
/// None if it cannot be one.
pub fn to_120(scale: f64) -> Option<u32> {
    let v = scale * 120.0;
    if !v.is_finite() || v < MIN_120 as f64 || v > MAX_120 as f64 {
        return None;
    }
    Some(v.round() as u32)
}

/// The whole number a client that only knows whole scales is told: the
/// next one up (`wl_output.scale` and `preferred_buffer_scale`).
pub fn whole(scale: f64) -> i32 {
    (scale.ceil() as i32).max(1)
}

fn has_picture(data: &SurfaceData) -> bool {
    let state = data.data_map.get::<smithay::backend::renderer::utils::RendererSurfaceStateUserData>();
    state.is_some_and(|s| s.lock().unwrap().buffer().is_some())
}

/// Every surface the compositor knows of, with its data and the scale it
/// is drawn at (`Comp::scale_for`), which is its own screen's: windows (shown
/// or waiting for their first buffer, their subsurfaces and popups), layer
/// surfaces and their popups, the cursor's surface, a drag's icon (those two
/// to `CURSOR_NODES` surfaces).
fn each_surface(c: &Comp, mut f: impl FnMut(&WlSurface, &SurfaceData, f64)) {
    // Smithay's `with_surfaces` of a window and of a layer surface walks
    // its subsurfaces and its popups.
    for w in c.windows().chain(c.unmapped.iter()) {
        let drawn = c.draw_scale(c.window_screen(w)) * crate::app_scale::of_window(w);
        w.with_surfaces(|s, d| f(s, d, drawn));
    }
    for screen in c.screens.ids() {
        let drawn = c.draw_scale(screen);
        for l in layer_map_for_output(&c.screens[screen].output).layers() {
            l.with_surfaces(|s, d| f(s, d, drawn));
        }
    }
    // The launcher's, while it is kept off the screen (launcher.rs).
    if let Some(l) = c.launcher.kept() {
        let drawn = c.draw_scale(c.main_screen());
        l.with_surfaces(|s, d| f(s, d, drawn));
    }
    // Those that the compositor has not put on the screen yet (kept.rs).
    for (l, screen) in c.kept_off_screen() {
        let drawn = c.draw_scale(screen);
        l.with_surfaces(|s, d| f(s, d, drawn));
    }
    // The locked screen's, drawn over the cover in the output's own pass (lock_program.rs).
    for screen in c.screens.ids() {
        for l in c.lock_program.on(&c.screens[screen].output) {
            l.with_surfaces(|s, d| f(s, d, c.lock_scale(screen)));
        }
    }
    if let CursorImageStatus::Surface(s) = &c.cursor_status {
        let own = c.scale(c.pointer_screen());
        crate::render::each_in_cursor_tree(s, |s, d| f(s, d, own));
    }
    if let Some(icon) = c.drag_icon() {
        let drawn = c.draw_scale(c.pointer_screen()) * crate::app_scale::of(icon);
        crate::render::each_in_cursor_tree(icon, |s, d| f(s, d, drawn));
    }
}

impl Comp {
    /// The output's scale now.
    pub fn scale(&self, screen: ScreenId) -> f64 {
        self.screens[screen].output.current_scale().fractional_scale()
    }

    /// The way scales between whole numbers are drawn now.
    pub fn scale_way(&self, screen: ScreenId) -> Way {
        self.screens[screen].output.user_data().get::<WayCell>().map(|w| w.get()).unwrap_or_default()
    }

    /// Why the way in force is not the one asked, if it is not.
    pub fn scale_way_note(&self, screen: ScreenId) -> Option<String> {
        self.screens[screen].output.user_data().get::<WayCell>().and_then(|w| w.note())
    }

    fn way_cell(&self, screen: ScreenId) -> Option<&WayCell> {
        self.screens[screen].output.user_data().get::<WayCell>()
    }

    /// The exact size in points asked of the screen, whether or not it is at it now.
    pub fn asked_size(&self, screen: ScreenId) -> Option<(i32, i32)> {
        self.way_cell(screen).and_then(|w| w.asked.get())
    }

    /// The exact size the screen is at.
    pub fn exact_size(&self, screen: ScreenId) -> Option<(i32, i32)> {
        self.way_cell(screen).and_then(|w| w.exact())
    }

    /// The scale the scene is composed at, and that clients and the painter
    /// are told: the output's in the exact way, its next whole number in the
    /// shrink way (the composed picture is then shrunk to the screen).
    pub fn draw_scale(&self, screen: ScreenId) -> f64 {
        let s = self.scale(screen);
        match self.scale_way(screen) {
            Way::Shrink if s > 1.0 && s.fract() != 0.0 => s.ceil(),
            _ => s,
        }
    }

    /// The scale that the surfaces of the program that draws the locked screen are told: the
    /// output's; at an exact size, which no scale in 120ths need be, the whole number composed at,
    /// so that their pictures are shrunk once to the screen, as the composed picture is. (They are
    /// not in that picture: they are drawn over the cover, by themselves, at the same size.)
    pub fn lock_scale(&self, screen: ScreenId) -> f64 {
        match self.exact_size(screen) {
            Some(_) => self.draw_scale(screen),
            None => self.scale(screen),
        }
    }

    /// Why the shrink way cannot draw `scale` on this output, if it cannot
    /// (and is asked to: at a whole scale or below 1 there is nothing to
    /// refuse).
    pub fn shrink_refusal(&self, screen: ScreenId, scale: f64, way: Way) -> Option<String> {
        if way != Way::Shrink || scale <= 1.0 || scale.fract() == 0.0 {
            return None;
        }
        let Some(px) = mode_px(&self.screens[screen].output) else {
            return Some("the shrink way needs the output's size, and it has none".into());
        };
        let max = (self.max_texture as i64).min(SHRINK_MAX_SIDE);
        shrink_plan(px, scale, max).is_none().then(|| {
            format!(
                "the shrink way at {scale} would compose a picture over {max} pixels a side (the renderer's limit within {SHRINK_MAX_SIDE}) or {SHRINK_MAX_PIXELS} pixels"
            )
        })
    }

    /// Why `scale` cannot be the output's, if it cannot: below 1, one that
    /// makes the output larger in points than `LOGICAL_MAX_SIDE` (or the
    /// renderer's limit, if lower) a side.
    pub fn logical_refusal(&self, screen: ScreenId, scale: f64) -> Option<String> {
        logical_refused(mode_px(&self.screens[screen].output)?, scale, self.max_texture as i64)
    }

    /// The way at the start: the one asked, if the shrink way can draw the
    /// scale; else exact, and why (in the log and the control socket's
    /// `scale`).
    pub fn start_way(&mut self, screen: ScreenId, way: Way) {
        let note = self.shrink_refusal(screen, self.scale(screen), way);
        if let Some(n) = &note {
            tracing::warn!("{n}: drawn the exact way");
        }
        if let Some(w) = self.screens[screen].output.user_data().get::<WayCell>() {
            w.set(if note.is_some() { Way::Exact } else { way }, note);
        }
    }

    /// The shrink way's picture could not be made when drawing: the way
    /// becomes exact for real, every surface is told, and why is kept for
    /// the control socket's `scale`. Nothing is tried again at each frame.
    /// The caller schedules the next frame (unless its own frame failed:
    /// frame_failed's retry keeps its backoff).
    pub fn shrink_failed(&mut self, screen: ScreenId, why: String) {
        tracing::warn!("the shrink way's picture: {why}; drawn the exact way from now on");
        let note = format!("the shrink way failed when drawing: {why}");
        let is_on_trial = self.is_trial_failed(screen);
        if let Some(w) = self.screens[screen].output.user_data().get::<WayCell>() {
            w.set(Way::Exact, Some(note.clone()));
            // An exact size is only the shrink way's: on to the nearest 120th, after this frame.
            // (One on trial goes back to what was before: wish.rs.)
            if w.exact.take().is_some() && !is_on_trial {
                self.handle.insert_idle(move |state| {
                    if state.screens.ids().any(|s| s == screen) && state.scale_way(screen) == Way::Exact {
                        match state.change_screen(screen, Target::Kept, None, None) {
                            Ok(_) => {
                                let of_size = state.scale_way_note(screen).unwrap_or_default();
                                if let Some(w) = state.way_cell(screen) {
                                    w.set(Way::Exact, Some(format!("{note}; {of_size}")));
                                }
                            }
                            Err(e) => tracing::warn!("after the shrink way failed: {e}"),
                        }
                    }
                });
            }
        }
        self.refresh_factors();
        self.tell_scales();
        self.send_now();
        self.backend.redraw_all();
    }

    /// What the clients were told of a change is sent before the first
    /// picture of it is drawn. Else it goes at the end of the loop's turn,
    /// after that picture, and each client starts its own that much later.
    pub(crate) fn send_now(&mut self) {
        let _ = self.dh.flush_clients();
    }

    /// A surface told the scale it is to draw at (`scale_for`): its
    /// preferred buffer scale (the next whole number) and its fractional
    /// scale. Each is sent only when it changes, so this is cheap at every
    /// commit.
    ///
    /// One with a picture whose app is paused is told as the app goes on (paused.rs).
    pub fn tell_scale(&self, surface: &WlSurface, data: &SurfaceData, scale: f64) {
        if crate::paused::is_paused(surface) && has_picture(data) {
            return;
        }
        send_surface_state(surface, data, whole(scale), smithay::utils::Transform::Normal);
        with_fractional_scale(data, |fs| fs.set_preferred_scale(scale));
    }

    /// The scale a surface is drawn at: the cursor's (its surface and its
    /// subsurfaces), in the output's pass, at the output's scale; any other
    /// at `draw_scale` (in the shrink way, the whole number the picture is
    /// composed at), times its app's factor (app_scale.rs). The locked screen's
    /// are `lock_scale`. 9 of the outside reading of T352. The surface's
    /// parents are walked up to `CURSOR_NODES` (a deeper one is no cursor
    /// that is drawn: `render::cursor_surface_ok`).
    pub fn scale_for(&self, surface: &WlSurface) -> f64 {
        let screen = self.surface_screen(surface);
        if let CursorImageStatus::Surface(c) = &self.cursor_status {
            let mut s = surface.clone();
            for _ in 0..=crate::render::CURSOR_NODES {
                if &s == c {
                    return self.scale(screen);
                }
                match get_parent(&s) {
                    Some(p) => s = p,
                    None => break,
                }
            }
        }
        if surface.client().is_some_and(|c| crate::shell::draws_lock(&c)) {
            return self.lock_scale(screen);
        }
        self.draw_scale(screen) * crate::app_scale::of(surface)
    }

    /// `tell_scale` for all there are.
    pub fn tell_scales(&self) {
        each_surface(self, |s, d, scale| self.tell_scale(s, d, scale));
    }

    /// `tell_scale` for one surface, at its scale.
    pub fn tell_scale_one(&self, surface: &WlSurface) {
        let scale = self.scale_for(surface);
        with_states(surface, |data| self.tell_scale(surface, data, scale));
    }

    /// `tell_scale` for a surface and its subsurfaces (a cursor, an icon),
    /// to `CURSOR_NODES` of them, at `scale`.
    pub fn tell_scale_tree(&self, surface: &WlSurface, scale: f64) {
        crate::render::each_in_cursor_tree(surface, |s, d| self.tell_scale(s, d, scale));
    }

    /// Change the output's scale at run time (the control socket's
    /// `set_scale`). Everything follows before the next frame, in the
    /// order of this module's documentation. `way`: the way to draw it in
    /// (None: as now).
    pub fn set_scale(&mut self, screen: ScreenId, scale: f64, way: Option<Way>) -> Result<f64, String> {
        self.change_screen(screen, Target::Scale(scale), way, None)
    }

    /// The screen made `size` points, exactly (the module's notes): the shrink way's alone.
    pub fn set_size(&mut self, screen: ScreenId, size: (i32, i32), way: Option<Way>) -> Result<f64, String> {
        if way == Some(Way::Exact) {
            return Err("an exact size is drawn the shrink way: the exact way has scales in 120ths only".into());
        }
        self.change_screen(screen, Target::Size(size), Some(Way::Shrink), None)
    }

    /// The way alone is asked: the scale, or the exact size asked, stays.
    pub fn set_way_asked(&mut self, screen: ScreenId, way: Way) -> Result<f64, String> {
        match self.asked_size(screen) {
            Some(_) => self.change_screen(screen, Target::Kept, Some(way), None),
            None => self.set_scale(screen, self.scale(screen), Some(way)),
        }
    }

    /// The scale that `target` makes the screen's (of `px` pixels after the change) in `way`; the
    /// size asked and the size it is at after it, and what to say where those differ.
    #[allow(clippy::type_complexity)]
    fn scale_of(&self, screen: ScreenId, target: Target, way: Way, px: Option<(i32, i32)>) -> Result<(f64, Option<(i32, i32)>, Option<(i32, i32)>, Option<String>), String> {
        let in_120ths = |scale: f64| {
            to_120(scale).map(|s| s as f64 / 120.0).ok_or_else(|| format!("a scale is between {} and {}", MIN_120 as f64 / 120.0, MAX_120 as f64 / 120.0))
        };
        let max = (self.max_texture as i64).min(SHRINK_MAX_SIDE);
        let sized = |size: (i32, i32)| {
            let px = px.ok_or_else(|| "an exact size needs the output's size, and it has none".to_string())?;
            let scale = exact_scale(px, size)?;
            match sized_plan(px, size, max) {
                Some(_) => Ok(scale),
                None => Err(format!("{}x{} points would be composed into a picture over {max} pixels a side or {SHRINK_MAX_PIXELS} pixels", size.0, size.1)),
            }
        };
        match target {
            Target::Scale(scale) => Ok((in_120ths(scale)?, None, None, None)),
            Target::Size(size) => Ok((sized(size)?, Some(size), Some(size), None)),
            Target::Kept => {
                let Some((w, h)) = self.asked_size(screen) else { return Ok((in_120ths(self.scale(screen))?, None, None, None)) };
                let why = match sized((w, h)) {
                    Ok(scale) if way == Way::Shrink => return Ok((scale, Some((w, h)), Some((w, h)), None)),
                    Ok(_) => "needs the shrink way".to_string(),
                    Err(e) => format!("cannot be drawn ({e})"),
                };
                let ratio = px.map_or_else(|| self.scale(screen), |px| px.0 as f64 / w as f64);
                let scale = in_120ths(ratio.clamp(MIN_120 as f64 / 120.0, MAX_120 as f64 / 120.0))?;
                let points = px.map(|(pw, ph)| format!(", {:.0}x{:.0} points", (pw as f64 / scale).ceil(), (ph as f64 / scale).ceil())).unwrap_or_default();
                let note = format!("the exact size {w}x{h} {why}: at {}/120{points}, the nearest scale of 120ths", (scale * 120.0).round());
                Ok((scale, Some((w, h)), None, Some(note)))
            }
        }
    }

    /// `set_scale`, or with `mode` a screen of another size in pixels as well (a headless one's,
    /// `set_headless`): either changes its size in points, and the same follows.
    pub(crate) fn change_screen(&mut self, screen: ScreenId, target: Target, way: Option<Way>, mode: Option<Mode>) -> Result<f64, String> {
        let old = self.scale(screen);
        let old_way = self.scale_way(screen);
        let asked_way = way;
        let way = way.unwrap_or(old_way);
        let px = mode.map(|m| (m.size.w, m.size.h)).or_else(|| mode_px(&self.screens[screen].output));
        let (new, asked, exact, note) = self.scale_of(screen, target, way, px)?;
        if let Some(why) = self.shrink_refusal(screen, new, way).filter(|_| asked.is_none()).or_else(|| self.logical_refusal(screen, new)) {
            return Err(why);
        }
        if (new - old).abs() < f64::EPSILON && mode.is_none() {
            // The same scale: the way changes only when one is asked (the
            // way in force and why are kept otherwise).
            let was_exact = self.exact_size(screen);
            if let Some(w) = self.way_cell(screen) {
                w.asked.set(asked);
                w.exact.set(exact);
            }
            let is_way_asked = asked_way.is_some() && (way != old_way || self.scale_way_note(screen) != note);
            if is_way_asked || was_exact != exact {
                self.set_way(screen, way);
                if let Some(w) = self.way_cell(screen) {
                    w.set(way, note);
                }
            }
            return Ok(new);
        }
        let now = smithay::backend::input::InputTime::now();
        self.end_under_way(screen, "the scale changed", now);
        let pointer = self.seat.get_pointer().unwrap();
        if let Some(w) = self.screens[screen].output.user_data().get::<WayCell>() {
            w.set(way, note);
            w.asked.set(asked);
            w.exact.set(exact);
        }
        // The pointer stays on the same device pixel.
        self.hold_waits();
        let at = pointer.current_location();
        let under = self.screen_at(at);
        let corner = self.output_rect(under).loc;
        // Whose each window is, while every screen is where it was.
        let windows_on: Vec<(Window, ScreenId)> = self.windows().map(|w| (w.clone(), self.window_screen(w))).collect();
        let before = self.usable_rect(screen);
        // Which windows nobody has moved or resized since they were placed.
        let placed: Vec<(Window, bool)> = self.windows().filter(|w| self.window_screen(w) == screen).map(|w| (w.clone(), crate::state::untouched(w))).collect();

        self.screens[screen].output.change_current_state(mode, None, Some(Scale::Fractional(new)), None);
        self.line_up_screens(&windows_on);
        self.screens[screen].cursor_arrow = crate::cursor::arrow(whole(new));
        tracing::info!("the output's scale: {old} to {new}");
        self.lay_out_again(screen, placed, before);

        // The pointer on the same device pixel, in the new points (inside
        // the output: its far edges keep their pixel); what is under it is
        // told where it is now.
        // (One on a screen that only moved goes with it.)
        let out = self.output_rect(under);
        let inside = |v: f64, n: i32| v.clamp(0.0, (n.max(1) as f64 - 1.0 / 1024.0).max(0.0));
        let k = if under == screen { old / new } else { 1.0 };
        let on = at - corner.to_f64();
        let p: Point<f64, Logical> = out.loc.to_f64() + Point::from((inside(on.x * k, out.size.w), inside(on.y * k, out.size.h)));
        let p = self.hold_gives_way(p);
        self.pointer_to(p, now);
        self.send_now();

        // Drawn again in full.
        self.backend.redraw_all();
        tracing::info!("drawn the {} way", way.name());
        self.pointer_moved = true;
        self.schedule_redraw();
        Ok(new)
    }

    /// What follows a change of the screens, before the next frame: `screen`, which the change
    /// is to, is laid out again, and `windows`, which were in the usable area `before`, put into
    /// the room there is now.
    pub(crate) fn lay_out_again(&mut self, screen: ScreenId, placed: Vec<(Window, bool)>, before: Rectangle<i32, Logical>) {
        // Every surface told its scale before any configure.
        self.refresh_factors();
        self.tell_scales();

        // The shell's layer surfaces laid out on the new size (each told its
        // new size); every toplevel's bounds; then the usable area, and
        // maximized and fullscreen windows fitted to it (one configure each,
        // bounds included).
        self.launcher_lay();
        self.kept_lay();
        self.lock_program_lay();
        layer_map_for_output(&self.screens[screen].output).arrange();
        let windows: Vec<Window> = self.windows().chain(self.unmapped.iter()).cloned().collect();
        for w in &windows {
            self.tell_room(w, Size::default());
        }
        self.layers_changed_with(false);

        self.refit(placed, before);
        for w in &windows {
            self.reach_again(w);
        }
        // The configures of what changed (bounds): sent once.
        for w in &windows {
            if let Some(tl) = w.toplevel()
                && tl.is_initial_configure_sent()
            {
                crate::mode::configure(tl, true);
            }
        }
    }

    /// Before the windows of `screen` move: a move or a resize held by the pointer ends (the app
    /// is told it resizes no more), and the menus on it close. A drag of something goes on.
    pub(crate) fn end_under_way(&mut self, screen: ScreenId, why: &str, now: smithay::backend::input::InputTime) {
        self.end_menus_on(screen, why);
        // A move or resize counts from where the pointer and the window were in points.
        let pointer = self.seat.get_pointer().unwrap();
        if pointer.with_grab(|_, g| g.is::<crate::grabs::MoveGrab>() || g.is::<crate::grabs::ResizeGrab>()).unwrap_or(false) {
            pointer.unset_grab(self, smithay::utils::SERIAL_COUNTER.next_serial(), now);
        }
    }

    /// The menus and the other popups on `screen` close. A menu ends as at the lock (`end_menus`), with its
    /// grab, and not when the client answers popup_done (B2): the keyboard goes back to the popup's window.
    /// One on another screen stays, and so does its grab.
    pub(crate) fn end_menus_on(&mut self, screen: ScreenId, why: &str) {
        let menu = self.client_grab.as_ref().and_then(|g| Some((g.serial, g.popup.clone()?, g.popup_root.clone()?)));
        if let Some((serial, grab, root)) = menu
            && self.surface_screen(&root) == screen
        {
            self.end_menus(serial, grab);
        }
        self.dismiss_popups(Some(screen), why);
    }

    /// Windows of a screen whose usable area was `before`, put into the room there is now, from
    /// their homes (the module's notes); a maximized or fullscreen window's saved place is its home.
    pub(crate) fn refit(&mut self, windows: Vec<(Window, bool)>, before: Rectangle<i32, Logical>) {
        for (w, untouched) in windows {
            if crate::mode::mode_of(&w) != crate::mode::Mode::Normal {
                if let Some((r, area)) = crate::mode::saved_of(&w) {
                    with_home(&w, |h| {
                        h.get_or_insert(Home::at(r, area));
                    });
                }
                continue;
            }
            let Some(loc) = self.space.element_location(&w) else { continue };
            let now = crate::shape::geometry(&w).size;
            let home = home_of(&w, Rectangle::new(loc, now), before);
            let own = size_at_home(&w, &home, now);
            let size = self.fit_size(&w, own).unwrap_or(own);
            let want = if untouched { self.place_home(&w, own) } else { self.keep_proportion(&w, &home, size) };
            let at = self.mode_reach_sized(&w, want, size);
            if at != loc {
                self.space.relocate_element(&w, at);
            }
            ask_size(&w, size, now);
            with_home(&w, |h| *h = Some(Home { asked: size, was: now, ..home }));
            self.tell_room(&w, size);
        }
    }

    /// Keeps a window's place in the usable area `area` it is in, before it is moved out of it.
    pub(crate) fn keep_home(&self, w: &Window, area: Rectangle<i32, Logical>) {
        if crate::mode::mode_of(w) != crate::mode::Mode::Normal {
            return; // Its saved place is its home (`refit`).
        }
        let Some(loc) = self.space.element_location(w) else { return };
        let home = home_of(w, Rectangle::new(loc, crate::shape::geometry(w).size), area);
        with_home(w, |h| *h = Some(home));
    }

    /// A window moved `by` points to the right, and the places kept for it with it.
    pub(crate) fn shift_window(&mut self, w: &Window, by: i32) {
        if let Some(loc) = self.space.element_location(w) {
            self.space.relocate_element(w, (loc.x + by, loc.y));
        }
        crate::mode::shift_saved(w, by);
        with_home(w, |h| {
            if let Some(h) = h {
                h.rect.loc.x += by;
                h.area.loc.x += by;
            }
        });
    }

    /// After a screen changed its size in points: those right of it move, with their windows and
    /// the places kept for them, so that nothing changes on them.
    pub(crate) fn line_up_screens(&mut self, windows: &[(Window, ScreenId)]) {
        let mut ids: Vec<ScreenId> = self.screens.ids().collect();
        ids.sort_by_key(|&s| self.output_rect(s).loc.x);
        let mut right = 0;
        for screen in ids {
            let at = self.output_rect(screen);
            let by = right - at.loc.x;
            right += at.size.w;
            if by == 0 {
                continue;
            }
            let output = self.screens[screen].output.clone();
            let to = (at.loc.x + by, at.loc.y);
            output.change_current_state(None, None, None, Some(to.into()));
            self.space.map_output(&output, to);
            for (w, _) in windows.iter().filter(|(_, on)| *on == screen) {
                self.shift_window(w, by);
            }
        }
    }

    /// The way changed, the scale not: the layout in points is the same;
    /// every surface is told the scale it is to draw at now, the frames'
    /// pieces are asked again at it, and the output is drawn again.
    pub fn set_way(&mut self, screen: ScreenId, way: Way) {
        if let Some(w) = self.screens[screen].output.user_data().get::<WayCell>() {
            w.set(way, None);
        }
        self.refresh_factors();
        self.tell_scales();
        self.send_now();
        tracing::info!("the output's scale {} drawn the {} way", self.scale(screen), way.name());
        self.backend.redraw_all();
        self.schedule_redraw();
    }

    /// Every popup dismissed (the lock), or every one on a screen (`only`: a change of its scale).
    pub(crate) fn dismiss_popups(&mut self, only: Option<ScreenId>, by: &str) {
        // A finished popup first: it is off the seat's grab only through this (finished.rs).
        self.finished_goes();
        let is_meant = |screen| only.is_none_or(|o| o == screen);
        let windows = self.windows().chain(self.unmapped.iter()).filter(|w| is_meant(self.window_screen(w)));
        let mut roots: Vec<WlSurface> = windows.filter_map(|w| w.toplevel().map(|t| t.wl_surface().clone())).collect();
        for screen in self.screens.ids().filter(|s| is_meant(*s)) {
            roots.extend(layer_map_for_output(&self.screens[screen].output).layers().map(|l| l.wl_surface().clone()));
        }
        for root in roots {
            let popups: Vec<PopupKind> = PopupManager::popups_for_surface(&root).map(|(p, _)| p).collect();
            for p in popups {
                tracing::debug!(target: "rouge_compositor::popup_grab", "popup dismissed: {by}");
                let _ = PopupManager::dismiss_popup(&root, &p);
            }
        }
    }

    /// The usable area changed for another reason than the scale (a
    /// reserving piece came, or its zone grew), from `before`: a window in
    /// `Normal` that nobody moved or resized (`untouched`: the person's
    /// grabs, or a size its client took on its own) whose frame, its bar
    /// included, is no longer inside the area is placed again from its
    /// home, as at a change of scale, once: the cascade from the home's size
    /// if that fits (moved in, its size kept, nothing asked), else the
    /// fitted size at the area's top left (one configure). One the person
    /// moved stays where they put it, or comes back in reach (its caller,
    /// `Comp::reach_again`); one still inside is not touched, unless
    /// it is a modal dialog of a window that took another place or size: that
    /// goes over its middle again (dialogs.rs), after it. One that stands where
    /// it was kept (sessions.rs) is placed again from there, and one that was
    /// asked for another size and has not drawn it yet is asked anew: the room
    /// may be what it was before.
    pub(crate) fn refit_to_usable(&mut self, screen: ScreenId, before: Rectangle<i32, Logical>) {
        let u = self.usable_rect(screen);
        // One that comes back, on its way: offered its size for this room.
        for w in self.unmapped.iter().filter(|w| self.window_screen(w) == screen && crate::state::is_returned(w) && crate::mode::mode_of(w) == crate::mode::Mode::Normal) {
            let Some(tl) = w.toplevel().filter(|t| t.is_initial_configure_sent()) else { continue };
            let Some(home) = with_home(w, |h| *h).flatten() else { continue };
            let own = size_at_home(w, &home, Size::default());
            let size = self.fit_size(w, own).unwrap_or(own);
            ask_size(w, size, home.asked);
            with_home(w, |h| *h = Some(Home { asked: size, was: size, ..home }));
            crate::mode::configure(tl, true);
        }
        // (A window is under its dialogs, so its turn comes before theirs.)
        let windows: Vec<Window> = self.windows().filter(|w| self.window_screen(w) == screen).cloned().collect();
        let mut changed: Vec<Window> = windows.iter().filter(|w| crate::mode::mode_of(w) == crate::mode::Mode::Maximized).cloned().collect();
        for w in windows {
            let is_returned = crate::state::is_returned(&w);
            if crate::mode::mode_of(&w) != crate::mode::Mode::Normal || !(is_returned || crate::state::untouched(&w)) {
                continue;
            }
            let Some(loc) = self.space.element_location(&w) else { continue };
            let now = crate::shape::geometry(&w).size;
            let bar = Comp::bar_of(&w);
            let frame = Rectangle::new((loc.x, loc.y.saturating_sub(bar)).into(), (now.w, now.h.saturating_add(bar)).into());
            let follows = crate::dialogs::is_modal(&w) && crate::dialogs::parent_of(&w).is_some_and(|p| changed.contains(&p));
            let is_asked = asked_of(&w).is_some();
            if !follows && !is_returned && !is_asked && u.contains_rect(frame) {
                continue;
            }
            let home = home_of(&w, Rectangle::new(loc, now), before);
            let own = size_at_home(&w, &home, now);
            let size = self.fit_size(&w, own).unwrap_or(own);
            let want = if is_returned { self.keep_proportion(&w, &home, size) } else { self.place_home(&w, own) };
            let mut at = self.mode_reach_sized(&w, want, size);
            if is_returned && w.user_data().get::<RefCell<WinData>>().is_some_and(|d| d.borrow().is_aside) {
                at = self.uncovering(&w, at, size);
            }
            if is_returned && !is_asked && at == loc && size == now {
                continue;
            }
            tracing::info!(
                "window {} placed again in the usable area: {},{} {}x{} to {},{} {}x{}",
                crate::state::win_id(&w),
                loc.x,
                loc.y,
                now.w,
                now.h,
                at.x,
                at.y,
                size.w,
                size.h
            );
            if at != loc {
                self.space.relocate_element(&w, at);
            }
            if at != loc || size != now {
                changed.push(w.clone());
            }
            ask_size(&w, size, now);
            with_home(&w, |h| *h = Some(Home { asked: size, was: now, ..home }));
            if let Some(tl) = w.toplevel()
                && tl.is_initial_configure_sent()
            {
                crate::mode::configure(tl, true);
            }
        }
    }

    /// A window taken out of a mode with a home (kept at a change of scale
    /// while it was in the mode): the home fitted to the area as it is now,
    /// at its proportion of the room; None without one. (Its caller,
    /// `mode_restore`, brings it onto the usable area, whatever a kept place says.)
    pub(crate) fn home_restore(&self, w: &Window) -> Option<Rectangle<i32, Logical>> {
        let h = with_home(w, |h| *h).flatten()?;
        let own = in_bounds(w, h.rect.size);
        let size = self.fit_size(w, own).unwrap_or(own);
        let at = self.keep_proportion(w, &h, size);
        with_home(w, |slot| *slot = Some(Home { asked: size, was: size, ..h }));
        self.tell_room(w, size);
        Some(Rectangle::new(at, size))
    }

    /// A window comes back that was kept as `rect` in the room `area`
    /// (sessions.rs): that is its home. The size it is offered: that one in the
    /// bounds that its client set, fitted to the area as it is now.
    pub(crate) fn returns_home(&self, w: &Window, rect: Rectangle<i32, Logical>, area: Rectangle<i32, Logical>) -> Size<i32, Logical> {
        let own = in_bounds(w, rect.size);
        let size = self.fit_size(w, own).unwrap_or(own);
        if let Some(d) = w.user_data().get::<RefCell<WinData>>() {
            let mut d = d.borrow_mut();
            d.touched = true;
            d.home = Some(Home { rect, area, asked: size, was: size });
        }
        size
    }

    /// Where such a window goes with the first picture of its client; None for any
    /// other. Asked for another size if this one does not fit.
    ///
    /// A picture of another size than the one offered is its client's choice (a
    /// terminal's is a whole number of cells). It is then of that size at its
    /// home, unless it was offered less than that for want of room: what was kept
    /// of a larger screen stays. Its place at home is the same in either case.
    pub(crate) fn place_returned(&self, w: &Window) -> Option<Point<i32, Logical>> {
        if !crate::state::is_returned(w) || crate::dialogs::parent_of(w).is_some() {
            return None;
        }
        let mut home = with_home(w, |h| *h).flatten()?;
        let now = crate::shape::geometry(w).size;
        let asked = asked_of(w);
        if asked.is_none() && now != home.asked && home.asked == in_bounds(w, home.rect.size) {
            home.rect.size = now;
        }
        // (Asked again since, it has not drawn that yet: it stands as if it had.)
        let size = asked.or_else(|| self.fit_size(w, now)).unwrap_or(now);
        ask_size(w, size, now);
        with_home(w, |h| *h = Some(Home { asked: size, was: now, ..home }));
        Some(self.mode_reach_sized(w, self.keep_proportion(w, &home, size), size))
    }

    /// A moved window's place when the usable area's size in points
    /// changes: its home's, at the same fraction (0 to 1) of the room around
    /// it, its size `s1` now; then whole inside the area (`whole_inside`).
    /// Its home's own place when the area is the home's again, even over an
    /// edge: the person put it there.
    fn keep_proportion(&self, w: &Window, home: &Home, s1: Size<i32, Logical>) -> Point<i32, Logical> {
        let (loc, s0, before, now) = (home.rect.loc, home.rect.size, home.area, self.usable_rect(self.window_screen(w)));
        if now == before && s1 == s0 {
            return loc;
        }
        let along = |p: i32, o0: i32, l0: i32, o1: i32, l1: i32, s0: i32, s1: i32| -> i32 {
            let (room0, room1, off) = (l0 as i64 - s0 as i64, l1 as i64 - s1 as i64, p as i64 - o0 as i64);
            let at = if room0 <= 0 || room1 <= 0 || off < 0 || off > room0 {
                o1 as i64 + off
            } else {
                o1 as i64 + ((off as f64 / room0 as f64).clamp(0.0, 1.0) * room1 as f64).round() as i64
            };
            at.clamp(i32::MIN as i64, i32::MAX as i64) as i32
        };
        let at = Point::from((
            along(loc.x, before.loc.x, before.size.w, now.loc.x, now.size.w, s0.w, s1.w),
            along(loc.y, before.loc.y, before.size.h, now.loc.y, now.size.h, s0.h, s1.h),
        ));
        whole_inside(at, s1, Comp::bar_of(w), self.place_area(self.window_screen(w)))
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
    fn whole_inside_or_from_the_start() {
        // The room under the shell's bar on a 640x400 screen, for a window
        // with a bar of its own (T956).
        let area = Rectangle::new((0, 28).into(), (640, 372).into());
        let at = |x: i32, y: i32, w: i32, h: i32| {
            let p = whole_inside((x, y).into(), (w, h).into(), 28, area);
            (p.x, p.y)
        };
        // Inside: not moved. Over an edge: as little as it takes.
        assert_eq!(at(100, 80, 300, 200), (100, 80));
        assert_eq!(at(500, 300, 300, 200), (340, 200));
        assert_eq!(at(-50, 0, 300, 200), (0, 56));
        // As long as the room, or longer: from its start.
        assert_eq!(at(500, 300, 640, 344), (0, 56));
        assert_eq!(at(500, 300, 900, 400), (0, 56));
        // The largest numbers there are.
        assert_eq!(at(i32::MAX, i32::MIN, i32::MAX, i32::MAX), (0, 56));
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
    fn nudged_so_the_screen_divides() {
        // 3840x2160 at 1.5 is 2560x1440: kept.
        assert_eq!(nudge(1.5, (3840, 2160)), 1.5);
        // 2256x1504 at 1.5 is 1504x1002.67: nudged to 188/120 (1440x960).
        assert_eq!(nudge(1.5, (2256, 1504)), 188.0 / 120.0);
        // 2560x1600 at 1.5: 192/120 (1600x1000).
        assert_eq!(nudge(1.5, (2560, 1600)), 1.6);
        // 2560x1600 at 1.25: 2048x1280, kept.
        assert_eq!(nudge(1.25, (2560, 1600)), 1.25);
        // Whole scales of an even screen are kept.
        assert_eq!(nudge(2.0, (2560, 1600)), 2.0);
        // A screen no scale near divides (a prime width): the step itself.
        assert_eq!(nudge(1.5, (1999, 1000)), 1.5);
        for (step, got) in steps((2560, 1600)) {
            assert!((got - step).abs() <= step * 0.08 + 1e-9, "{step} -> {got}");
        }
    }

    #[test]
    fn shrink_bounded() {
        // 2560x1600 at 1.6: 1600x1000 points, composed at 2.
        assert_eq!(shrink_size((2560, 1600), 1.6, SHRINK_MAX_SIDE), Some((3200, 2000)));
        // 3840x2160 at 1.5: 5120x2880.
        assert_eq!(shrink_size((3840, 2160), 1.5, SHRINK_MAX_SIDE), Some((5120, 2880)));
        // Whole scales and scales up to 1 are not shrunk.
        assert_eq!(shrink_size((3840, 2160), 2.0, SHRINK_MAX_SIDE), None);
        assert_eq!(shrink_size((3840, 2160), 0.75, SHRINK_MAX_SIDE), None);
        assert_eq!(shrink_size((3840, 2160), 0.25, SHRINK_MAX_SIDE), None);
        // 4K just above 1: 3809x2143 points at 2 is 7618x4286, 32.6 million
        // pixels: within.
        assert!(shrink_size((3840, 2160), 121.0 / 120.0, SHRINK_MAX_SIDE).is_some());
        // 8K just above 1: 15234x8570, over the bounds.
        assert_eq!(shrink_size((7680, 4320), 121.0 / 120.0, SHRINK_MAX_SIDE), None);
        // 8K at 1.5: 10240x5760, 59 million pixels: within.
        assert_eq!(shrink_size((7680, 4320), 1.5, SHRINK_MAX_SIDE), Some((10240, 5760)));
        // At 7.5 the next whole scale is 8: 4K is 512x288 points, 4096x2304.
        assert_eq!(shrink_size((3840, 2160), 7.5, SHRINK_MAX_SIDE), Some((4096, 2304)));
        // A screen of no size, or none at all: not shrunk (review 8).
        assert_eq!(shrink_size((0, 0), 1.5, SHRINK_MAX_SIDE), None);
        assert_eq!(shrink_size((1920, 0), 1.5, SHRINK_MAX_SIDE), None);
        // Sizes in whole 120ths, not floating division (review 13): 1.4
        // divides these exactly.
        assert_eq!(shrink_size((2688, 1512), 168.0 / 120.0, SHRINK_MAX_SIDE), Some((3840, 2160)));
        assert_eq!(shrink_size((2800, 1750), 168.0 / 120.0, SHRINK_MAX_SIDE), Some((4000, 2500)));
        assert_eq!(shrink_size((1400, 1050), 168.0 / 120.0, SHRINK_MAX_SIDE), Some((2000, 1500)));
        // A scale that does not divide: the size in points rounded up, as
        // the output's (1920 at 361/120 is 638.2 points: 639, at 4).
        assert_eq!(shrink_size((1920, 1080), 361.0 / 120.0, SHRINK_MAX_SIDE), Some((2556, 1440)));
        // The renderer's own limit (review 9).
        assert_eq!(shrink_size((1200, 900), 1.5, 1000), None);
        assert_eq!(shrink_size((1200, 900), 1.5, 1600), Some((1600, 1200)));
    }

    #[test]
    fn review_nudge_and_bounds() {
        // Within 8% of the scale asked, never more (review 12): 1.85 on
        // 1366x768 has no scale within 8% that divides: kept.
        assert_eq!(nudge(1.85, (1366, 768)), 1.85);
        // The nearest measured from the scale asked, before rounding.
        assert_eq!(nudge(1.295, (1920, 1080)), 160.0 / 120.0);
        // Every result within 8%, over many screens and steps.
        for w in (600..4000).step_by(37) {
            for h in (400..2600).step_by(53) {
                for q in 4..=12 {
                    let step = q as f64 / 4.0;
                    let got = nudge(step, (w, h));
                    assert!((got - step).abs() <= step * 0.08 + 1e-12, "{step} on {w}x{h}: {got}");
                }
            }
        }
        // The range checked before rounding (review 14).
        assert_eq!(to_120(0.249), None);
        assert_eq!(to_120(8.001), None);
        assert_eq!(to_120(0.25), Some(30));
        assert_eq!(to_120(8.0), Some(960));
        // The same panel either way round (review 15).
        let a = default_for(&panel(1700, 1000, (200, 100), false)).0;
        let b = default_for(&panel(1000, 1700, (100, 200), false)).0;
        assert_eq!(a, b);
        let a = default_for(&panel(1904, 1600, (406, 406), false)).0;
        let b = default_for(&panel(1600, 1904, (406, 406), false)).0;
        assert_eq!(a, b);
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

    /// A3 and B1 of the outside review: one calculation, bounded whatever
    /// it is given, and its picture shown on exactly the screen.
    #[test]
    fn shrink_plans() {
        // The case where the two calculations disagreed: Smithay's space
        // makes 2688 / 1.4 1921 points (1920.0000000000002 rounded up).
        let p = shrink_plan((2688, 1512), 1.4, 3840).unwrap();
        assert_eq!((p.at, p.picture, p.shown, p.screen), (2, (3840, 2160), (3840.0, 2160.0), (2688, 1512)));
        // At a scale that does not divide the screen, the part shown is
        // within the picture, and shown × scale / at is the screen.
        for (px, scale) in [((1920, 1080), 1.75), ((1001, 1001), 7.25), ((2560, 1600), 1.25), ((3840, 2160), 1.5)] {
            let p = shrink_plan(px, scale, SHRINK_MAX_SIDE).unwrap();
            assert!(p.shown.0 <= p.picture.0 as f64 && p.shown.1 <= p.picture.1 as f64, "{px:?} {scale}");
            assert!((p.shown.0 * scale / p.at as f64 - px.0 as f64).abs() < 1e-9, "{px:?} {scale}");
            assert!((p.shown.1 * scale / p.at as f64 - px.1 as f64).abs() < 1e-9, "{px:?} {scale}");
            assert_eq!(p.screen, px);
        }
        // Its own bounds, whatever limit it is given; no scale that is not one.
        assert_eq!(shrink_plan((20000, 100), 1.5, i64::MAX), None);
        assert_eq!(shrink_plan((10000, 10000), 1.5, i64::MAX), None);
        assert_eq!(shrink_plan((1920, 1080), f64::NAN, i64::MAX), None);
        assert_eq!(shrink_plan((1920, 1080), 0.0, i64::MAX), None);
        assert_eq!(shrink_plan((1920, 1080), 2.0, i64::MAX), None);
        assert_eq!(shrink_plan((0, 1080), 1.5, i64::MAX), None);
    }

    /// T2901: an exact size, and the picture shrunk from it.
    #[test]
    fn exact_sizes() {
        // Apple's default on a 13-inch panel: 16/9, which is no 120th (213/120 is 1443x902).
        let s = exact_scale((2560, 1600), (1440, 900)).unwrap();
        assert!((s - 16.0 / 9.0).abs() < 1e-12, "{s}");
        assert_eq!(((2560.0 / s).ceil(), (1600.0 / s).ceil()), (1440.0, 900.0));
        assert_eq!(((2560.0 / s).round(), (1600.0 / s).round()), (1440.0, 900.0));
        let p = sized_plan((2560, 1600), (1440, 900), SHRINK_MAX_SIDE).unwrap();
        assert_eq!((p.at, p.picture, p.shown, p.screen), (2, (2880, 1800), (2880.0, 1800.0), (2560, 1600)));
        let p = sized_plan((2560, 1600), (1680, 1050), SHRINK_MAX_SIDE).unwrap();
        assert_eq!((p.at, p.picture), (2, (3360, 2100)));
        // 4/3, a 120th too: the screen's shape, so taken.
        assert_eq!(sized_plan((2560, 1600), (1920, 1200), SHRINK_MAX_SIDE).unwrap().picture, (3840, 2400));
        // The panel with a camera's housing is 20:13, so 16:10 is not its shape.
        assert!(exact_scale((2560, 1664), (1440, 900)).is_err());
        assert!(exact_scale((2560, 1664), (1470, 956)).is_err(), "1.7415 across and 1.7406 down");
        assert_eq!(sized_plan((2560, 1664), (1440, 936), SHRINK_MAX_SIDE).unwrap().picture, (2880, 1872));
        // Whole ratios, and what cannot be.
        assert_eq!(exact_scale((2560, 1600), (1280, 800)), Ok(2.0));
        assert_eq!(exact_scale((2560, 1600), (2560, 1600)), Ok(1.0));
        for bad in [(2880, 1800), (0, 0), (-1440, -900), (160, 100), (1440, 901)] {
            assert!(exact_scale((2560, 1600), bad).is_err(), "{bad:?}");
        }
        assert_eq!(sized_plan((2560, 1600), (1440, 900), 2800), None);
        // Every size of a screen's shape comes out as itself, however the division rounds.
        for px in [(2560, 1600), (2560, 1664), (3024, 1964), (3456, 2234), (3840, 2160), (2688, 1512)] {
            let (mut a, mut b) = px;
            while b != 0 {
                (a, b) = (b, a % b);
            }
            for k in 1..=a {
                let size = (px.0 / a * k, px.1 / a * k);
                if let Ok(s) = exact_scale(px, size) {
                    assert_eq!(((px.0 as f64 / s).ceil() as i32, (px.1 as f64 / s).ceil() as i32), size, "{px:?}");
                }
            }
        }
    }

    /// A4 of the outside review: a bound on the output's size in points.
    #[test]
    fn logical_bound() {
        assert!(logical_refused((3840, 2160), 0.25, i64::MAX).is_some());
        assert_eq!(logical_refused((3840, 2160), 0.5, i64::MAX), None);
        assert!(logical_refused((3840, 2160), 0.5, 4096).is_some());
        assert_eq!(logical_refused((1280, 800), 0.25, i64::MAX), None);
        // 1 or more: never, whatever the screen and the limit.
        assert_eq!(logical_refused((15360, 8640), 1.0, 4096), None);
        assert_eq!(logical_refused((3840, 2160), f64::NAN, i64::MAX), None);
    }
}
