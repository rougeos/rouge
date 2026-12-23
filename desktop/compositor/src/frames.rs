//! Shadows and rounded corners from a window's geometry (T120 stage 2 (ii);
//! docs/window-frames.md), made from the painter's pieces (painter.rs).
//!
//! A window gets them when it has declared a corner radius (for now
//! through the check's `test_radius`: the shape protocol is stage 4), or
//! has a server frame (decorations.rs: our radius, the shadow around the
//! bar and the content, the content's bottom corners cut here), and is not
//! maximized or fullscreen. Without the painter's mask its corners are
//! square; without its shadow (no painter yet, or a piece refused) it has
//! a plain shadow made in code (T329: a window is never left without one).
//!
//! - **The shadow** is one picture from the painter, a nine-slice: its four
//!   corners drawn as they are, its four edges stretched, its center never
//!   drawn. The painter says how far it reaches outside the window (the
//!   piece's `b`) and how large its corners are (`a`).
//! - **The corners**, on OpenGL ES (T377): the window's surfaces (its
//!   subsurfaces too, not its popups) are cut to its rounded rectangle as
//!   they are drawn, in a shader (render.rs, `Rounded`): the design's
//!   continuous corner at the radius in the output's pixels, anti-aliased,
//!   whatever the buffer (shared memory, dmabuf, through a viewport) and
//!   whatever the scale. Only the squares at the corners go through that
//!   program, in the frame's own pass; the painter's mask is not asked.
//! - **The corners**, on pixman (the mask path): pixman cannot clip a
//!   surface by a picture (Smithay's pixman frame takes masks for opacity
//!   only), so the window's body is drawn as three rectangles of its own
//!   surfaces (the strip between the top corners, the full-width middle,
//!   the strip between the bottom corners), and each corner from a small
//!   copy of the client's pixels there, multiplied by the painter's corner
//!   mask. The copies are remade when the window commits. A window whose
//!   buffer is not shared memory shown whole (a dmabuf, which pixman is
//!   never given on a screen; a viewport's crop or scale; a buffer
//!   transform) keeps square corners, and the log says so once for it.
//!
//! Each window has its own copies of what it draws, so that no two
//! elements of a frame share a buffer (the damage tracker follows
//! elements by their buffer).

use std::{cell::RefCell, collections::HashMap};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            element::memory::MemoryRenderBuffer,
            utils::{CommitCounter, with_renderer_surface_state},
        },
    },
    desktop::Window,
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel,
    backend::renderer::element::solid::SolidColorBuffer,
    utils::{Logical, Physical, Point, Rectangle, Size, Transform},
    wayland::shm::with_buffer_contents,
};

use crate::{
    painter::{Appearance, CORNER_MASK, Key, RADIUS_MAX, SHADOW, SHADOW_SIDE_MAX, SPINNER, SPINNER_CELL_MAX, SPINNER_COLUMNS, SPINNER_PHASES},
    state::{Comp, WinData},
};

/// The most a shadow may reach outside its window, in points: the design's
/// largest, the active window's (`shadow-window`, `0 18px 41px` in light and
/// dark: 18 + 41 below the window; T155, T329). Each window's shadow piece is
/// asked with room for it.
pub const SHADOW_REACH_MAX: u32 = 59;

/// The shadow made in code, when there is no piece: how far it reaches
/// (points), and how dark it is at the window's edge, active and inactive.
const MADE_SHADOW_REACH: u32 = 16;
const MADE_SHADOW_ALPHA: (f32, f32) = (0.28, 0.14);
/// The same under a dark window: as much darker as the design's shadow is.
const MADE_SHADOW_ALPHA_DARK: (f32, f32) = (0.49, 0.29);
/// The line just outside the window's edge, one point wide, that the shadow made in code has as
/// the piece does (T622): red, green, blue and alpha. The design's `--window-outline`
/// (kit/design/theme.css); `window-outline.test.mjs` in the kit keeps the two equal.
const MADE_OUTLINE: [u8; 4] = [0, 0, 0, 56];
/// The same around a dark window, active and inactive.
const MADE_OUTLINE_DARK: [u8; 4] = [0, 0, 0, 230];
const MADE_OUTLINE_DARK_INACTIVE: [u8; 4] = [0, 0, 0, 217];

/// How dark the shadow made in code is at the window's edge, and its line.
fn made_look(active: bool, dark: bool) -> (f32, [u8; 4]) {
    match (dark, active) {
        (false, true) => (MADE_SHADOW_ALPHA.0, MADE_OUTLINE),
        (false, false) => (MADE_SHADOW_ALPHA.1, MADE_OUTLINE),
        (true, true) => (MADE_SHADOW_ALPHA_DARK.0, MADE_OUTLINE_DARK),
        (true, false) => (MADE_SHADOW_ALPHA_DARK.1, MADE_OUTLINE_DARK_INACTIVE),
    }
}

/// How far the curve of a window's corner of radius `r` runs in from the
/// window's sides, in points, with that of the line one point outside it:
/// the design's continuous corner runs 1.25 times its radius
/// (`corners::sd_continuous`), and the line's radius is a point larger. A
/// shadow's picture with less room than this for its corners has them
/// squashed, and the line stands off the window there (T622).
fn corner_run(r: u32) -> u32 {
    (1.25 * f64::from(r + 1) - 1.0).ceil() as u32
}

/// How much of the window the active shadow's picture holds inside each
/// corner, in points. The design blurs it so widely (41 points) that a
/// small box casts a weaker one than a window does: with only the corners'
/// curve in it (23 points) it had 57% of the design's strength beside the
/// window. With this much it is within 2 of 255 (T832). The other windows'
/// shadow, blurred 17 points, needs no more than the curve.
const SHADOW_INSIDE: u32 = 60;

/// The shadow piece for a window of radius `r` (points) whose shorter side
/// is `short`, as a frame asks it: a square with room for the largest reach
/// around the corners' curves, and for `SHADOW_INSIDE` or what fits of it
/// in the piece's bound (all of it up to scale 2.1). A window too small for
/// two such corners is asked the curve's: they would be cut where they
/// meet, and the shadow, stronger below than above, would show a step
/// there. None when even the curve is over the bound (a large radius at a
/// large scale).
pub fn shadow_key(r: u32, active: bool, scale: f64, appearance: Appearance, short: u32) -> Option<Key> {
    let px = |v: u32| (v as f64 * scale).round() as u32;
    let s120 = (scale * 120.0).round() as u32;
    // Odd: the picture's one middle pixel is what is stretched.
    let side = |inside: u32| 2 * px(SHADOW_REACH_MAX + inside) + 1;
    let curve = side(corner_run(r));
    let side = if active && short >= 2 * SHADOW_INSIDE { side(SHADOW_INSIDE).min((SHADOW_SIDE_MAX - 1) | 1).max(curve) } else { curve };
    Key::new(SHADOW, (r << 1) | u32::from(!active), side, side, s120, appearance, "")
}

/// One picture to draw: a buffer, the part of it (in its pixels), and
/// where (logical).
pub type Slice = (MemoryRenderBuffer, Rectangle<f64, Logical>, Rectangle<i32, Logical>);

/// A distance in points from a window's surface origin, in pixels: times
/// the scale, rounded half up, the same way on both sides of the origin
/// (`round` takes halves away from zero, which would make a part that
/// crosses the origin a pixel longer than its length rounded up: 7 of the
/// outside reading of T352). So a length always lands on its pixels
/// rounded down or up, never more. A float's cast to i32 saturates.
pub fn edge(d: i64, scale: f64) -> i32 {
    (d as f64 * scale + 0.5).floor() as i32
}

/// Where a rectangle of a window's (`r`, logical, absolute) lands in
/// pixels, from the pixel of the window's surface origin (`anchor`): each
/// edge is its distance from the origin in pixels (`edge`). The window's
/// own parts (its bar's pieces, its shadow, its corners, the cuts of its
/// surfaces, its dark layer) and its popups are placed by this one rule,
/// and so is its root surface, which Smithay places at the origin's pixel
/// plus its own size rounded: so two of these that share an edge in points
/// share it in pixels, and the bar meets the content, at any scale and
/// wherever the window sits (T352, C1 of the outside reading). Not placed
/// by it: a subsurface, which Smithay places at its offset rounded plus its
/// size rounded (at a fractional scale its far edge can be a pixel off a
/// part's: ours to change only with Smithay's placing).
///
/// A fullscreen window's backdrop (the output's rectangle, from its
/// centered surface's origin) still reaches the output's last row and
/// column: the output's size in points is its pixels over the scale
/// rounded up (Smithay's space), so the two distances `a` and `b` from the
/// origin to the edges sum to at least the pixels; rounded half up, the
/// pair loses less than half a pixel each, and both lose only when their
/// fractions sum to what the size exceeds the pixels by, which they then
/// lose exactly (5 of the outside reading of T352, checked at 1366x768 at
/// 1.25 and 1440x900 at 1.75). Summed in i64.
pub fn snap(anchor: Point<i32, Logical>, r: Rectangle<i32, Logical>, scale: f64) -> Rectangle<i32, Physical> {
    let e = |v: i64, a: i32| edge(v - a as i64, scale);
    let (x0, y0) = (e(r.loc.x as i64, anchor.x), e(r.loc.y as i64, anchor.y));
    let (x1, y1) = (e(r.loc.x as i64 + r.size.w as i64, anchor.x), e(r.loc.y as i64 + r.size.h as i64, anchor.y));
    Rectangle::new((x0, y0).into(), (x1.saturating_sub(x0).max(0), y1.saturating_sub(y0).max(0)).into())
}

/// `snap`'s place moved to the window's surface origin's pixel
/// (`render_loc`): where a part of the window is drawn on the output.
/// Summed saturating (A of the second outside reading of T352).
pub fn place(render_loc: Point<i32, Physical>, anchor: Point<i32, Logical>, r: Rectangle<i32, Logical>, scale: f64) -> Rectangle<i32, Physical> {
    let p = snap(anchor, r, scale);
    Rectangle::new((render_loc.x.saturating_add(p.loc.x), render_loc.y.saturating_add(p.loc.y)).into(), p.size)
}

/// What a window's frame draws this frame.
#[derive(Default, Clone)]
pub struct Frame {
    /// Behind the window.
    pub shadow: Option<Shadow>,
    /// Over the window's corners (the mask path).
    pub corners: Vec<Slice>,
    /// Its surfaces cut to its rounded rectangle in a shader (OpenGL ES).
    pub round: Option<Round>,
    /// The dark layer of a stuck window, cut the same (with `round`):
    /// where, and its one black pixel.
    pub dim_round: Option<(Rectangle<i32, Logical>, MemoryRenderBuffer)>,
    /// A server frame's bar, its buttons and its title (decorations.rs),
    /// over the window.
    pub bar: Vec<Slice>,
    /// The rectangles the window's own surfaces are cut to (logical,
    /// absolute); empty: drawn whole.
    pub body: Vec<Rectangle<i32, Logical>>,
    /// What the window's mode lets be seen of its surfaces (mode.rs;
    /// logical, absolute): a too-large buffer cropped.
    pub clip: Option<Rectangle<i32, Logical>>,
    /// Where its surfaces are drawn from its place (mode.rs: a fullscreen
    /// window's smaller buffer centered; it then has a backdrop, so a
    /// frame).
    pub offset: Point<i32, Logical>,
    /// A fullscreen window's black backdrop (mode.rs), behind it.
    pub backdrop: Option<(Rectangle<i32, Logical>, SolidColorBuffer)>,
    /// A window whose app is not answering (D202; `stuck_prepare`): the
    /// dark layer over its content, cut as its surfaces are, in front of
    /// them and behind its corners (themselves darkened) and its bar.
    pub dim: Vec<(Rectangle<i32, Logical>, SolidColorBuffer)>,
    /// Its spinner, in front of the dark layer.
    pub spinner: Option<Slice>,
    /// Its rounded outline, on either renderer (logical, absolute; the
    /// radius in points; only the bottom corners round): what its material
    /// is cut by (blur.rs).
    pub outline: Option<(Rectangle<i32, Logical>, u32, bool)>,
}

/// How dark the layer over a window that is not answering is.
pub const STUCK_DIM: f32 = 0.35;
/// The spinner's side, in points.
pub const SPINNER_SIDE: i32 = 32;
/// One turn of the spinner (the system's, kit/design/cursors).
pub const SPINNER_PERIOD_MS: u128 = 960;

impl Frame {
    /// Whether it draws anything (a window with none is drawn plainly).
    pub fn draws(&self) -> bool {
        self.shadow.is_some()
            || !self.corners.is_empty()
            || self.round.is_some()
            || !self.bar.is_empty()
            || !self.body.is_empty()
            || self.clip.is_some()
            || self.backdrop.is_some()
            || !self.dim.is_empty()
            || self.spinner.is_some()
    }
}

/// The spinner shown over every window whose app is not answering (S4):
/// one buffer of one cell for the whole compositor (the phase is the
/// clock's, the same for every window), what it holds (the sheet's number
/// and the phase; None: the still ring drawn in code), and whether its
/// timer is armed.
#[derive(Default)]
pub struct Spin {
    copy: Option<SpinCopy>,
    /// The pointer's own cell (a spinner cursor's; cursor.rs), apart from
    /// the windows' so that neither size replaces the other each frame.
    cursor_copy: Option<SpinCopy>,
    /// The phase of the frame being prepared (read once a frame).
    phase: u32,
    pub timer: bool,
}

/// The shared cell: its buffer, its side in pixels, and the sheet and
/// phase last tried in it (None: no sheet), with whether that copy was
/// made (false: the still ring is in it).
type SpinCopy = (MemoryRenderBuffer, i32, Option<(Option<(u64, u32)>, bool)>);

/// What a window's corner copies were made from (the mask path): the
/// mask's key and number, the root's commit, whether stuck, the geometry.
type CornersFrom = (Key, u64, CommitCounter, bool, Rectangle<i32, Logical>);

/// A content smaller than this a side (points) gets no spinner (S7).
pub const SPINNER_MIN: i32 = 16;

/// A window cut to its rounded rectangle in a shader (render.rs,
/// `RoundClip`): its geometry (logical, absolute), its radius in points,
/// and whether only its bottom corners are round (a server frame's bar
/// rounds its own top).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub rect: Rectangle<i32, Logical>,
    pub radius: u32,
    pub bottom_only: bool,
    /// The last frame's cut, when it was another (its rectangle where the
    /// window is now): both are damaged (render.rs, `Rounded`).
    pub was: Option<(Rectangle<i32, Logical>, u32, bool)>,
}

/// What a window is rounded and shadowed by: its radius, the rectangle the
/// shadow goes around, and whether only the bottom corners are cut (a
/// server frame's bar rounds its own top).
pub struct Shape {
    pub radius: u32,
    pub shadow: Rectangle<i32, Logical>,
    pub bottom_only: bool,
    /// Its app is not answering: the corners are darkened (D202).
    pub dim: bool,
}

/// A window's own copies, kept between frames.
#[derive(Default)]
pub struct WinFrame {
    /// Which shadow piece the slices were cut from (its key and number).
    shadow_from: Option<(Key, u64)>,
    shadow: Vec<(MemoryRenderBuffer, i32, i32)>,
    shadow_a: i32,
    shadow_b: i32,
    /// The shadow made in code the slices hold, when there is no piece: all
    /// that its pixels come from (its radius in points, the scale's bits,
    /// whether active, and whether dark).
    shadow_made: Option<(u32, u64, bool, bool)>,
    /// Which mask and which commit the corners were copied from.
    /// (And whether they were darkened: its app not answering.)
    /// (And the geometry they were cut at.)
    corners_from: Option<CornersFrom>,
    corners: Option<([MemoryRenderBuffer; 4], i32)>,
    /// A server frame's pieces.
    pub(crate) bar: crate::decorations::BarCopies,
    /// The dark layer's buffers, one a rectangle, kept so that they keep
    /// their ids (at most the body's three).
    dim: Vec<SolidColorBuffer>,
    /// A rounded window's dark layer: one black pixel, stretched.
    dim_px: Option<MemoryRenderBuffer>,
    /// How it was cut in the last frame (its radius and corners), so that
    /// a change is drawn in full.
    /// How it was cut in the last frame drawn on the output, and in the
    /// one being prepared (radius, bottom only, the rectangle relative to
    /// the window): a picture or a timing pass prepares a frame that the
    /// output's damage tracker never sees, so the first is moved on only
    /// after the output's frame (`frames_shown`).
    round_shown: Option<(u32, bool, Rectangle<i32, Logical>)>,
    round_now: Option<(u32, bool, Rectangle<i32, Logical>)>,
    /// The radius its corners were drawn with in the last frame (0:
    /// square), for the control socket's `radius_drawn`.
    pub drawn: u32,
    /// Whether the log has said that its corners cannot be rounded.
    told_square: bool,
}

impl WinFrame {
    /// Its app answers again: what it kept for the stuck look goes.
    pub fn stuck_ended(&mut self) {
        self.dim = Vec::new();
        self.dim_px = None;
    }
}

impl Comp {
    /// Build each framed window's frame for the next picture (before each
    /// frame; asks the painter for what is missing).
    pub fn frames_prepare(&mut self) {
        self.frame_draws.clear();
        let scale = self.draw_scale();
        let s120 = (scale * 120.0).round() as u32;
        // Front to back, and the pointer before them: past the number of
        // pieces the painter is asked for (painter.rs, `WANTED_MAX`), those
        // furthest behind go without (T867). What is drawn over what is not
        // decided here (render.rs).
        let windows: Vec<Window> = self.space.elements().rev().cloned().collect();
        // The spinner's phase for this frame: the clock's (the first with
        // reduced motion), the same for every window.
        self.spin.phase = if self.reduced_motion { 0 } else { ((self.start.elapsed().as_millis() % SPINNER_PERIOD_MS) * SPINNER_PHASES as u128 / SPINNER_PERIOD_MS) as u32 };
        // The pointer's cursor: its piece, and a spinner cursor's cell.
        let mut spinning = self.cursor_prepare(scale, s120);
        for w in &windows {
            let Some(data) = w.user_data().get::<RefCell<WinData>>() else { continue };
            let mut frame = Frame::default();
            self.bar_prepare(w, data, &mut frame);
            let stuck = !self.answering(w);
            // A server frame: our radius, the shadow around the whole frame,
            // the content's bottom corners (the bar rounds its own top).
            // Otherwise the radius the window declared, around its content.
            let shape = match self.frame_rect(w).filter(|_| !frame.bar.is_empty()) {
                Some(f) => Some(Shape { radius: crate::decorations::FRAME_RADIUS, shadow: f, bottom_only: true, dim: stuck }),
                // A shape object's radius (0: square, no shadow), else the
                // check's test radius.
                None => match self.shape_radius(w) {
                    Some(r) => Some(r).filter(|r| *r > 0),
                    None => data.borrow().radius,
                }
                .and_then(|radius| {
                    Some(Shape { radius, shadow: Rectangle::new(self.space.element_location(w)?, crate::shape::geometry(w).size), bottom_only: false, dim: stuck })
                }),
            };
            data.borrow_mut().frame.drawn = 0;
            if let Some(shape) = shape {
                self.shadow_and_corners(w, data, shape, scale, s120, &mut frame);
            }
            // A change of how it is cut in a shader shows in no element's
            // own damage (the same surfaces, the same commits): its old and
            // new corners are damaged (render.rs, `Rounded`), the rectangle
            // kept relative to the window. A window that starts or stops
            // being cut is drawn in full (its elements are not `Rounded`
            // on both sides of the change).
            if let Some(loc) = self.space.element_location(w) {
                let rel = |rect: Rectangle<i32, Logical>, d: Point<i32, Logical>| Rectangle::new(rect.loc + d, rect.size);
                let round_now = frame.round.map(|r| (r.radius, r.bottom_only, rel(r.rect, Point::default() - loc)));
                let shown = data.borrow().frame.round_shown;
                if shown != round_now {
                    match (&mut frame.round, shown) {
                        (Some(round), Some((radius, bottom_only, rect))) => round.was = Some((rel(rect, loc), radius, bottom_only)),
                        _ => self.backend.redraw_all(),
                    }
                }
                data.borrow_mut().frame.round_now = round_now;
            }
            frame.clip = self.mode_clip(w);
            frame.backdrop = self.mode_backdrop_draw(w);
            frame.offset = self.mode_offset(w);
            if stuck {
                spinning |= self.stuck_prepare(w, data, scale, s120, &mut frame);
            } else if !data.borrow().frame.dim.is_empty() || data.borrow().frame.dim_px.is_some() {
                data.borrow_mut().frame.stuck_ended();
            }
            if frame.draws() {
                self.frame_draws.insert(crate::state::win_id(w), frame);
            }
        }
        // The spinner turns: the next frame is asked for, by a timer of
        // its own (asking from here would be undone by the frame being
        // drawn); never while nothing is spinning.
        if spinning && !self.spin.timer {
            let wait = self.frame_duration();
            let timer = smithay::reexports::calloop::timer::Timer::from_duration(wait);
            self.spin.timer = self
                .handle
                .insert_source(timer, |_, _, state| {
                    state.spin.timer = false;
                    state.schedule_redraw();
                    smithay::reexports::calloop::timer::TimeoutAction::Drop
                })
                .is_ok();
        }
    }

    /// A window whose app is not answering (D202; docs/window-frames.md):
    /// the dark layer over its content, cut to the body as its surfaces
    /// are (its corners are darkened copies), and the spinner centered on
    /// it, clipped to it, none on a content under `SPINNER_MIN` a side
    /// (S7). The spinner is the one shared cell (`Spin`, S4): the
    /// painter's sheet, the phase by the clock, copied at most once a
    /// frame whatever the number of windows; the still ring drawn in code
    /// when there is no sheet. Nothing here waits on the painter, and
    /// nothing looks at other windows (S5). True if this window's spinner
    /// turns: a sheet, motion not reduced, and the spinner on the output.
    fn stuck_prepare(&mut self, w: &Window, data: &RefCell<WinData>, scale: f64, s120: u32, frame: &mut Frame) -> bool {
        let Some(loc) = self.space.element_location(w) else { return false };
        let content = Rectangle::new(loc + frame.offset, crate::shape::geometry(w).size);
        let content = match frame.clip {
            Some(c) => content.intersection(c),
            None => Some(content),
        };
        let Some(content) = content.filter(|c| !c.is_empty()) else { return false };
        // A window cut in a shader: its dark layer is one rectangle, cut the
        // same (render.rs).
        if frame.round.is_some() {
            let mut wd = data.borrow_mut();
            let wf = &mut wd.frame;
            wf.dim = Vec::new();
            let px = wf.dim_px.get_or_insert_with(|| MemoryRenderBuffer::from_slice(&[0, 0, 0, 255], Fourcc::Argb8888, (1, 1), 1, Transform::Normal, None));
            frame.dim_round = Some((content, px.clone()));
        }
        let mut rects: Vec<Rectangle<i32, Logical>> = if frame.round.is_some() {
            Vec::new()
        } else if frame.body.is_empty() {
            vec![content]
        } else {
            frame.body.clone()
        };
        if let Some(c) = frame.clip {
            rects = rects.iter().filter_map(|r| r.intersection(c)).collect();
        }
        rects.retain(|r| !r.is_empty());
        {
            let mut wd = data.borrow_mut();
            let wf = &mut wd.frame;
            let color = [0.0, 0.0, 0.0, STUCK_DIM];
            wf.dim.resize_with(rects.len(), || SolidColorBuffer::new((0, 0), color));
            for (r, b) in rects.iter().zip(wf.dim.iter_mut()) {
                b.update(r.size, color);
                frame.dim.push((*r, b.clone()));
            }
        }

        // The spinner: 32 points centered on the content, clipped to it.
        // On a rounded window it is drawn only whole: centered on a content
        // of at least its size, its disc is inside the rounded body; cut by
        // a smaller one, it would reach into the cut corners (F8).
        let min = if frame.body.is_empty() && frame.round.is_none() { SPINNER_MIN } else { SPINNER_SIDE };
        if content.size.w < min || content.size.h < min {
            return false;
        }
        let at = Rectangle::<i32, Logical>::new(
            (content.loc.x + (content.size.w - SPINNER_SIDE) / 2, content.loc.y + (content.size.h - SPINNER_SIDE) / 2).into(),
            (SPINNER_SIDE, SPINNER_SIDE).into(),
        );
        let Some(shown) = at.intersection(content) else { return false };
        let side = ((SPINNER_SIDE as f64 * scale).round() as u32).clamp(1, SPINNER_CELL_MAX);
        let turning = !self.reduced_motion && self.output_rect().overlaps(shown);
        let Some((buf, sheet)) = self.spinner_cell(false, side, s120) else { return false };
        // The part of the cell shown, in its pixels.
        let k = side as f64 / SPINNER_SIDE as f64;
        let src = Rectangle::<f64, Logical>::new(
            ((shown.loc.x - at.loc.x) as f64 * k, (shown.loc.y - at.loc.y) as f64 * k).into(),
            (shown.size.w as f64 * k, shown.size.h as f64 * k).into(),
        );
        frame.spinner = Some((buf, src, shown));
        turning && sheet
    }

    /// The shared spinner cell for this frame, `side` pixels: copied from
    /// the sheet when the frame's phase or the sheet changes, so once a
    /// frame at most; the still ring when there is no sheet. True with it:
    /// whether a sheet is drawn.
    /// `pointer`: the pointer's own cell, not the windows'.
    pub(crate) fn spinner_cell(&mut self, pointer: bool, side: u32, s120: u32) -> Option<(MemoryRenderBuffer, bool)> {
        let phase = self.spin.phase;
        let key = Key::new(SPINNER, 0, side * SPINNER_COLUMNS, side * SPINNER_COLUMNS, s120, Appearance::Light, "")?;
        self.painter.want(&key);
        let n = side as i32;
        let slot = if pointer { &mut self.spin.cursor_copy } else { &mut self.spin.copy };
        if slot.as_ref().is_none_or(|(_, s, _)| *s != n) {
            *slot = Some((MemoryRenderBuffer::new(Fourcc::Argb8888, (n, n), 1, Transform::Normal, None), n, None));
        }
        let sheet = self.painter.current(&key).and_then(|p| Some((p.number, p.px()?)));
        let want = sheet.map(|(number, _)| (number, phase));
        let slot = if pointer { &mut self.spin.cursor_copy } else { &mut self.spin.copy };
        let (buf, _, holds) = slot.as_mut()?;
        // Tried once a frame at most, whether the copy is made or fails.
        if holds.is_none_or(|(tried, _)| tried != want) {
            let mut copied = false;
            let _ = buf.render().draw(|dst: &mut [u8]| -> Result<_, ()> {
                copied = match sheet {
                    Some((_, px)) => crate::painter::spinner_cell(px, side, phase, dst),
                    None => false,
                };
                if !copied {
                    still_ring(dst, n);
                }
                Ok(vec![Rectangle::from_size((n, n).into())])
            });
            *holds = Some((want, copied));
            self.frames.spinner_copies += 1;
        }
        let drawn = holds.is_some_and(|(_, copied)| copied);
        Some((buf.clone(), drawn))
    }

    /// A rounded window's shadow and corners.
    fn shadow_and_corners(&mut self, w: &Window, data: &RefCell<WinData>, shape: Shape, scale: f64, s120: u32, frame: &mut Frame) {
        let Shape { radius, shadow: around, bottom_only, dim: stuck } = shape;
        let Some(tl) = w.toplevel() else { return };
        let full = crate::mode::mode_of(w) != crate::mode::Mode::Normal;
        let active = tl.with_pending_state(|s| s.states.contains(xdg_toplevel::State::Activated));
        if full {
            return;
        }
        let Some(loc) = self.space.element_location(w) else { return };
        let geo = crate::shape::geometry(w);
        let g = Rectangle::new(loc, geo.size);
        // The largest radius up to the one asked that a rectangle can have.
        let fit = |s: Size<i32, Logical>| radius.min(RADIUS_MAX).min(s.w.max(0) as u32 / 2).min(s.h.max(0) as u32 / 2);
        let px = |v: u32| (v as f64 * scale).round() as u32;

        // The shadow: state is the radius, doubled, plus one when inactive.
        // The radius by what the shadow goes around: a content one point high
        // under our bar has no corners to cut, and still a shadow. In the
        // window's own appearance: dark's is stronger (T812).
        let r = fit(around.size);
        if r == 0 {
            return;
        }
        let appearance = crate::shape::appearance(w);
        let key = shadow_key(r, active, scale, appearance, around.size.w.min(around.size.h).max(0) as u32);
        if let Some(key) = &key {
            self.painter.want(key);
        }
        {
            let mut wf = data.borrow_mut();
            let wf = &mut wf.frame;
            match key.as_ref().and_then(|k| Some((k, self.painter.current(k)?))) {
                Some((key, p)) => {
                    let n = key.width() as i32;
                    if wf.shadow_from.as_ref().is_none_or(|(k, num)| k != key || *num != p.number) {
                        let a = p.a.clamp(1, (n - 1) / 2);
                        let b = p.b.clamp(0, a);
                        wf.shadow = nine_slices(p.px().unwrap_or_default(), n, a);
                        wf.shadow_a = a;
                        wf.shadow_b = b;
                        wf.shadow_from = Some((key.clone(), p.number));
                        wf.shadow_made = None;
                    }
                }
                // No piece (none yet, no painter, or refused): ours.
                None => {
                    let made = (r, scale.to_bits(), active, appearance == Appearance::Dark);
                    if wf.shadow_made != Some(made) {
                        let b = px(MADE_SHADOW_REACH) as i32;
                        let a = px(MADE_SHADOW_REACH + corner_run(r)) as i32;
                        let n = 2 * a + 1;
                        let look = made_look(active, appearance == Appearance::Dark);
                        wf.shadow = nine_slices(&made_shadow(n, px(r) as i32, b, look, scale as f32), n, a);
                        wf.shadow_a = a;
                        wf.shadow_b = b;
                        wf.shadow_made = Some(made);
                        wf.shadow_from = None;
                    }
                }
            }
            frame.shadow = Some(Shadow { slices: wf.shadow.clone(), a: wf.shadow_a, b: wf.shadow_b, around });
        }

        let r = fit(g.size);
        if r == 0 {
            return;
        }
        frame.outline = Some((g, r, bottom_only));

        // The corners: in a shader (OpenGL ES), cut as the surfaces are
        // drawn; nothing is copied and no mask is asked.
        if self.shader_corners {
            let mut wd = data.borrow_mut();
            wd.frame.corners = None;
            wd.frame.corners_from = None;
            wd.frame.drawn = r;
            frame.round = Some(Round { rect: g, radius: r, bottom_only, was: None });
            return;
        }
        // Else the mask path, for a buffer it can read.
        let surface = tl.wl_surface().clone();
        if let Some(why) = mask_refusal(&surface, geo, r as i32) {
            let mut wd = data.borrow_mut();
            wd.frame.corners = None;
            wd.frame.corners_from = None;
            if !wd.frame.told_square {
                wd.frame.told_square = true;
                tracing::info!("window {}: cannot round its corners on this renderer ({why}): they stay square", wd.id);
            }
            return;
        }
        let side = px(r);
        if let Some(key) = Key::new(CORNER_MASK, r, side, side, s120, Appearance::Light, "") {
            self.painter.want(&key);
            let mask = self.painter.current(&key).and_then(|p| Some((p.px()?.to_vec(), p.number)));
            let mut wd = data.borrow_mut();
            let wf = &mut wd.frame;
            let commit = with_renderer_surface_state(&surface, |s| s.current_commit()).unwrap_or_default();
            match mask {
                Some((mask, number)) => {
                    let from = (key.clone(), number, commit, stuck, geo);
                    if wf.corners_from.as_ref() != Some(&from) {
                        wf.corners = corner_copies(&surface, geo.loc, geo.size, r as i32, &mask, side as i32, stuck);
                        wf.corners_from = Some(from);
                    }
                    if let Some((bufs, n)) = &wf.corners {
                        wf.drawn = r;
                        let ri = r as i32;
                        let (x0, y0, x1, y1) = (g.loc.x, g.loc.y, g.loc.x + g.size.w - ri, g.loc.y + g.size.h - ri);
                        let src = Rectangle::from_size((*n as f64, *n as f64).into());
                        let places = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)];
                        for (i, (b, (x, y))) in bufs.iter().zip(places).enumerate() {
                            if !bottom_only || i >= 2 {
                                frame.corners.push((b.clone(), src, Rectangle::new((x, y).into(), (ri, ri).into())));
                            }
                        }
                        frame.body = if bottom_only {
                            vec![
                                Rectangle::new(g.loc, (g.size.w, g.size.h - ri).into()),
                                Rectangle::new((g.loc.x + ri, g.loc.y + g.size.h - ri).into(), (g.size.w - 2 * ri, ri).into()),
                            ]
                        } else {
                            vec![
                            Rectangle::new((g.loc.x + ri, g.loc.y).into(), (g.size.w - 2 * ri, ri).into()),
                            Rectangle::new((g.loc.x, g.loc.y + ri).into(), (g.size.w, g.size.h - 2 * ri).into()),
                            Rectangle::new((g.loc.x + ri, g.loc.y + g.size.h - ri).into(), (g.size.w - 2 * ri, ri).into()),
                            ]
                        };
                    }
                }
                None => {
                    wf.corners_from = None;
                    wf.corners = None;
                }
            }
        }
    }
}

impl Comp {
    /// After a frame drawn on the output: how each window was cut in it is
    /// what the next frame's change is measured from.
    pub fn frames_shown(&mut self) {
        for w in self.space.elements() {
            if let Some(d) = w.user_data().get::<RefCell<WinData>>() {
                let mut d = d.borrow_mut();
                d.frame.round_shown = d.frame.round_now;
            }
        }
    }
}

/// A plain shadow made in code (premultiplied), `n` pixels a side, around a
/// window whose continuous corners have radius `r` and whose edges are `b` in
/// from the picture's: darkest at the window's edge and fading to nothing `b`
/// pixels out, with a line `line` pixels wide over it just outside the edge.
/// `look`: how dark it is at the edge, and the line's color ([`made_look`]).
fn made_shadow(n: i32, r: i32, b: i32, look: (f32, [u8; 4]), line: f32) -> Vec<u8> {
    let mut px = vec![0u8; (n * n * 4) as usize];
    let (alpha, [red, green, blue, opacity]) = look;
    // The window's rounded rectangle, centered: half its side.
    let half = f64::from(n) / 2.0;
    let side = half - f64::from(b);
    for y in 0..n {
        for x in 0..n {
            let d = crate::corners::sd_continuous(f64::from(x) + 0.5 - half, f64::from(y) + 0.5 - half, side, side, f64::from(r)) as f32;
            let t = (1.0 - d.max(0.0) / b.max(1) as f32).clamp(0.0, 1.0);
            // How much of the pixel the line covers: whole, or in part on a
            // corner and at a fractional scale.
            let covered = (d + 0.5).clamp(0.0, 1.0) * (line + 0.5 - d).clamp(0.0, 1.0);
            let over = covered * opacity as f32 / 255.0;
            let i = ((y * n + x) * 4) as usize;
            for (to, c) in px[i..i + 3].iter_mut().zip([blue, green, red]) {
                *to = (c as f32 * over).round() as u8;
            }
            px[i + 3] = ((over + alpha * t * t * (1.0 - over)) * 255.0).round() as u8;
        }
    }
    px
}

/// The eight outer slices of a nine-slice picture of `n` pixels a side
/// with corners of `a`, each its own buffer: the corners (top-left,
/// top-right, bottom-left, bottom-right), then the edges (top, bottom,
/// left, right). Each with its width and height.
fn nine_slices(px: &[u8], n: i32, a: i32) -> Vec<(MemoryRenderBuffer, i32, i32)> {
    let m = n - 2 * a;
    let cut = |x: i32, y: i32, w: i32, h: i32| {
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for row in y..y + h {
            let i = ((row * n + x) * 4) as usize;
            out.extend_from_slice(&px[i..i + (w * 4) as usize]);
        }
        (MemoryRenderBuffer::from_slice(&out, Fourcc::Argb8888, (w, h), 1, Transform::Normal, None), w, h)
    };
    vec![
        cut(0, 0, a, a),
        cut(n - a, 0, a, a),
        cut(0, n - a, a, a),
        cut(n - a, n - a, a, a),
        cut(a, 0, m, a),
        cut(a, n - a, m, a),
        cut(0, a, a, m),
        cut(n - a, a, a, m),
    ]
}

/// One part of a shadow to draw: its buffer, the part of it that is read
/// (in its pixels), and where on the output.
pub type PlacedSlice = (MemoryRenderBuffer, Rectangle<f64, Logical>, Rectangle<i32, Physical>);

/// A window's shadow as it is drawn: the slices of its picture, how far in
/// the picture's corners run (`a`) and the window's edges are (`b`), in
/// pixels at the scale the scene is composed at, and the rectangle it goes
/// around (logical, absolute).
#[derive(Clone)]
pub struct Shadow {
    slices: Vec<(MemoryRenderBuffer, i32, i32)>,
    a: i32,
    b: i32,
    pub around: Rectangle<i32, Logical>,
}

impl Shadow {
    /// What it covers, in points, rounded outward.
    pub fn bounds(&self, scale: f64) -> Rectangle<i32, Logical> {
        let e = (f64::from(self.b) / scale).ceil() as i32;
        let (g, grown) = (self.around, |v: i32| v.saturating_add(2 * e));
        Rectangle::new((g.loc.x.saturating_sub(e), g.loc.y.saturating_sub(e)).into(), (grown(g.size.w), grown(g.size.h)).into())
    }

    /// Its slices, with the part of each that is read and where it is
    /// drawn, around the window's rectangle on the output, `g`: pixel for
    /// pixel but for the edges, stretched along the window. So the picture's
    /// own pixels meet the window's edge at any scale; placed in points, it
    /// was drawn a pixel larger or smaller than it is at a fractional scale,
    /// and the line beside the edge was blurred and stood off it (T622). A
    /// window smaller than two corners has each cut where they meet.
    pub fn place(&self, g: Rectangle<i32, Physical>) -> Vec<PlacedSlice> {
        // The first corner, the edge and the last corner along one side:
        // where each is read from in its slice, where it is drawn, its length.
        let along = |at: i32, len: i32| {
            let (at, whole) = (at.saturating_sub(self.b), len.saturating_add(2 * self.b));
            let first = self.a.min(whole / 2);
            let last = self.a.min(whole - first);
            [(0, at, first), (0, at.saturating_add(first), whole - first - last), (self.a - last, at.saturating_add(whole - last), last)]
        };
        let (xs, ys) = (along(g.loc.x, g.size.w), along(g.loc.y, g.size.h));
        // In `nine_slices`' order: which part it is along each side.
        const PARTS: [(usize, usize); 8] = [(0, 0), (2, 0), (0, 2), (2, 2), (1, 0), (1, 2), (0, 1), (2, 1)];
        // A stretched edge is read a pixel inside its ends along the
        // stretch, so that filtering does not blend in the clear outside.
        let read = |part: usize, from: i32, shown: i32, n: i32| match part {
            1 if n > 2 => (1, n - 2),
            1 => (0, n),
            _ => (from, shown),
        };
        self.slices
            .iter()
            .zip(PARTS)
            .filter_map(|((buf, w, h), (i, j))| {
                let ((from_x, x, dw), (from_y, y, dh)) = (xs[i], ys[j]);
                let ((sx, sw), (sy, sh)) = (read(i, from_x, dw, *w), read(j, from_y, dh, *h));
                let src = Rectangle::new((f64::from(sx), f64::from(sy)).into(), (f64::from(sw), f64::from(sh)).into());
                (dw > 0 && dh > 0 && sw > 0 && sh > 0).then(|| (buf.clone(), src, Rectangle::new((x, y).into(), (dw, dh).into())))
            })
            .collect()
    }
}

/// Why the mask path cannot round a surface's corners at its geometry
/// `geo` (from the surface's origin) and radius `r`, if it cannot: its
/// buffer is not shared memory in ARGB or XRGB (a dmabuf, another format),
/// is transformed, is cropped or scaled by a viewport, has a buffer scale
/// over 4, does not hold the geometry's corners (a small root with the
/// content in subsurfaces), or a subsurface reaches a corner (the copies
/// are of the root's pixels only). None too when it has no buffer yet
/// (nothing is drawn).
pub fn mask_refusal(
    surface: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface,
    geo: Rectangle<i32, Logical>,
    r: i32,
) -> Option<&'static str> {
    use smithay::backend::renderer::{BufferType, buffer_type};
    use smithay::reexports::wayland_server::protocol::wl_shm::Format;
    let buffer = with_renderer_surface_state(surface, |s| {
        let buffer = s.buffer()?;
        if !matches!(buffer_type(buffer), Some(BufferType::Shm)) {
            return Some(Err("its buffer is not shared memory"));
        }
        if s.buffer_transform() != Transform::Normal {
            return Some(Err("its buffer is transformed"));
        }
        let (size, view) = (s.buffer_size()?, s.view()?);
        if view.src != Rectangle::from_size(size.to_f64()) || view.dst != size {
            return Some(Err("its buffer is cropped or scaled by a viewport"));
        }
        if !(1..=4).contains(&s.buffer_scale()) {
            return Some(Err("its buffer scale is over 4"));
        }
        if geo.loc.x < 0 || geo.loc.y < 0 || geo.loc.x.saturating_add(geo.size.w) > size.w || geo.loc.y.saturating_add(geo.size.h) > size.h {
            return Some(Err("its geometry reaches outside its buffer"));
        }
        Some(Ok((**buffer).clone()))
    })
    .flatten()?;
    let buffer = match buffer {
        Ok(b) => b,
        Err(why) => return Some(why),
    };
    let format = smithay::wayland::shm::with_buffer_contents(&buffer, |_, _, d| d.format).ok();
    if !matches!(format, Some(Format::Argb8888 | Format::Xrgb8888)) {
        return Some("its buffer is neither ARGB nor XRGB");
    }
    // A subsurface (with its own) reaching one of the corners' squares.
    let (x1, y1) = (geo.loc.x.saturating_add(geo.size.w).saturating_sub(r), geo.loc.y.saturating_add(geo.size.h).saturating_sub(r));
    let squares = [(geo.loc.x, geo.loc.y), (x1, geo.loc.y), (geo.loc.x, y1), (x1, y1)].map(|(x, y)| Rectangle::<i32, Logical>::new((x, y).into(), (r, r).into()));
    let reaches = smithay::wayland::compositor::get_children(surface).iter().any(|child| {
        let at = smithay::wayland::compositor::with_states(child, |st| {
            st.cached_state.get::<smithay::wayland::compositor::SubsurfaceCachedState>().current().location
        });
        let bbox = smithay::desktop::utils::bbox_from_surface_tree(child, at);
        squares.iter().any(|s| s.overlaps(bbox))
    });
    reaches.then_some("a subsurface reaches one of its corners")
}

/// The client's pixels at the four corners of its geometry, multiplied by
/// the mask (the top-left corner's, `ms` pixels a side, mirrored for the
/// others), and darkened by `STUCK_DIM` when `dim` (as the dark layer over
/// the rest of the window); with their side in the buffer's pixels. None when the buffer is
/// not shared memory, is transformed or cropped by a viewport, or is too
/// small.
fn corner_copies(
    surface: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface,
    geo_loc: Point<i32, Logical>,
    geo_size: smithay::utils::Size<i32, Logical>,
    r: i32,
    mask: &[u8],
    ms: i32,
    dim: bool,
) -> Option<([MemoryRenderBuffer; 4], i32)> {
    let (buffer, bs, view, size) = with_renderer_surface_state(surface, |s| {
        let size = s.buffer_size()?;
        if s.buffer_transform() != Transform::Normal {
            return None;
        }
        Some((s.buffer()?.clone(), s.buffer_scale(), s.view()?, size))
    })??;
    // A viewport's crop or scale: not handled here.
    if view.src != Rectangle::from_size(size.to_f64()) || view.dst != size {
        return None;
    }
    if !(1..=4).contains(&bs) || ms <= 0 || mask.len() < (ms * ms * 4) as usize {
        return None;
    }
    let n = r * bs;
    let corners = [(false, false), (true, false), (false, true), (true, true)];
    // The four corners' pixels, copied raw out of the client's memory
    // (painter::pool_read); everything else is computed from these copies,
    // after Smithay has said the pool was read whole. Their memory is made
    // before: nothing is allocated while the pool is read.
    let row = (n * 4) as usize;
    let mut raw = vec![vec![0u8; row * n as usize]; 4];
    let opaque = with_buffer_contents(&buffer, |ptr, len, d| {
        let opaque = match d.format {
            smithay::reexports::wayland_server::protocol::wl_shm::Format::Argb8888 => false,
            smithay::reexports::wayland_server::protocol::wl_shm::Format::Xrgb8888 => true,
            _ => return None,
        };
        let (w, h) = (d.width, d.height);
        let (stride, offset) = (usize::try_from(d.stride).ok()?, usize::try_from(d.offset).ok()?);
        // (Smithay checked the buffer against its pool when it was made;
        // checked again, on what is mapped now.)
        let end = stride.checked_mul(usize::try_from(h).ok()?).and_then(|v| v.checked_add(offset))?;
        if stride < usize::try_from(w).ok()?.checked_mul(4)? || end > len {
            return None;
        }
        let mut at = [(0usize, 0usize); 4];
        for (k, (right, bottom)) in corners.into_iter().enumerate() {
            let x0 = if right { (geo_loc.x + geo_size.w - r) * bs } else { geo_loc.x * bs };
            let y0 = if bottom { (geo_loc.y + geo_size.h - r) * bs } else { geo_loc.y * bs };
            if x0 < 0 || y0 < 0 || x0 + n > w || y0 + n > h {
                return None;
            }
            at[k] = (x0 as usize, y0 as usize);
        }
        crate::painter::pool_read(&mut raw[..], |raw| {
            for (dst, (x0, y0)) in raw.iter_mut().zip(&at) {
                for y in 0..n as usize {
                    let src = offset + (y0 + y) * stride + x0 * 4;
                    // SAFETY: src + row <= offset + stride * h <= len
                    // (checked above, x0 + n <= w, stride >= w * 4), and dst
                    // holds n rows of `row` bytes.
                    unsafe { std::ptr::copy_nonoverlapping(ptr.add(src), dst.as_mut_ptr().add(y * row), row) };
                }
            }
        });
        Some(opaque)
    })
    .ok()??;
    let mut out = Vec::with_capacity(4);
    for ((right, bottom), src) in corners.into_iter().zip(&raw) {
        let mut px = vec![0u8; (n * n * 4) as usize];
        for y in 0..n {
            let my = if bottom { n - 1 - y } else { y } * ms / n;
            for x in 0..n {
                let mx = if right { n - 1 - x } else { x } * ms / n;
                let m = mask[((my * ms + mx) * 4 + 3) as usize] as u32;
                let o = ((y * n + x) * 4) as usize;
                for c in 0..4 {
                    let v = if opaque && c == 3 { 255 } else { src[o + c] as u32 };
                    // Under the black layer at STUCK_DIM, as over the body
                    // (premultiplied "over"): the colors at 65%, the
                    // opacity at 65% plus the layer's 35% (Astra 8).
                    let v = match (dim, c) {
                        (false, _) => v,
                        (true, 3) => (v * 65 + 255 * 35 + 50) / 100,
                        (true, _) => v * 65 / 100,
                    };
                    px[o + c] = ((v * m + 127) / 255) as u8;
                }
            }
        }
        out.push(MemoryRenderBuffer::from_slice(&px, Fourcc::Argb8888, (n, n), 1, Transform::Normal, None));
    }
    let arr: [MemoryRenderBuffer; 4] = out.try_into().ok()?;
    Some((arr, n))
}

/// Frames by window id, for the scene.
pub type Draws = HashMap<u64, Frame>;

/// The spinner when the painter has none: one still ring (no arc: nothing
/// turns without the painter), light gray on a dark disc, drawn in code into
/// `dst`, `n` pixels a side (premultiplied ARGB).
fn still_ring(dst: &mut [u8], n: i32) {
    let c = n as f32 / 2.0;
    let disc = c;
    let (track, width) = (0.5875 * disc, (0.2375 * disc).max(1.0));
    for y in 0..n {
        for x in 0..n {
            let d = ((x as f32 + 0.5 - c).powi(2) + (y as f32 + 0.5 - c).powi(2)).sqrt();
            let a_disc = (disc - d + 0.5).clamp(0.0, 1.0);
            let a_ring = (width / 2.0 - (d - track).abs() + 0.5).clamp(0.0, 1.0);
            // A dark disc at 80%, the ring over it light gray.
            let (v, a) = (0xd0 as f32 * a_ring, (0.8 * a_disc) * (1.0 - a_ring) + a_ring * a_disc);
            let v = (v * a_disc).round() as u8;
            let i = ((y * n + x) * 4) as usize;
            dst[i..i + 4].copy_from_slice(&[v, v, v, (a * 255.0).round() as u8]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SHADOW_INSIDE, SHADOW_REACH_MAX, Shadow, corner_run, made_look, made_shadow, nine_slices, place, shadow_key};
    use crate::painter::{Appearance, RADIUS_MAX, SHADOW_SIDE_MAX};
    use smithay::utils::Rectangle;

    /// A of the second outside reading of T352: a part placed at the
    /// numbers' ends neither overflows nor panics.
    #[test]
    fn place_at_the_ends() {
        for scale in [1.0, 1.5, 8.0] {
            let r = place((i32::MAX - 3, i32::MIN + 3).into(), (i32::MIN, i32::MAX).into(), Rectangle::new((i32::MAX, i32::MIN).into(), (i32::MAX, i32::MAX).into()), scale);
            assert!(r.size.w >= 0 && r.size.h >= 0);
            let r = place((i32::MIN, i32::MAX).into(), (i32::MAX, i32::MIN).into(), Rectangle::new((i32::MIN, i32::MAX).into(), (5, 5).into()), scale);
            assert!(r.size.w >= 0 && r.size.h >= 0);
        }
    }

    /// The shadow made in code has the design's line just outside the
    /// window's edge, one point wide, over the shadow, and nothing of it
    /// further out (T622), in each appearance's strength (T812).
    #[test]
    fn made_shadow_has_the_outline() {
        for (line, active, dark) in [(1, true, false), (2, true, false), (1, false, false), (1, true, true), (2, true, true), (2, false, true)] {
            let (alpha, outline) = made_look(active, dark);
            let (r, b) = (18 * line, 16 * line);
            let n = 2 * (b + corner_run(18) as i32 * line) + 1;
            let px = made_shadow(n, r, b, (alpha, outline), line as f32);
            // The opacity `out` pixels above the window's top edge, at its middle.
            let at = |out: i32| f32::from(px[(((b - 1 - out) * n + n / 2) * 4 + 3) as usize]) / 255.0;
            let shadow = |out: i32| alpha * (1.0 - (out as f32 + 0.5) / b as f32).powi(2);
            let outline = f32::from(outline[3]) / 255.0;
            for out in 0..line {
                let want = outline + shadow(out) * (1.0 - outline);
                assert!((at(out) - want).abs() < 0.01, "{line} px: {out} out: {} for {want}", at(out));
            }
            for out in line..b {
                assert!((at(out) - shadow(out)).abs() < 0.01, "{line} px: {out} out: {} for {}", at(out), shadow(out));
            }
        }
    }

    /// A shadow's picture is a nine-slice: its corner has to be that of a
    /// window of any size, or the line stands off the window there. The one
    /// made in code is compared with a larger one's, and the piece asked
    /// of the painter has room for the same curve (T622).
    #[test]
    fn a_shadow_has_room_for_its_corners() {
        for r in 1..=RADIUS_MAX {
            for line in [1, 2] {
                let (rp, b) = (r as i32 * line, 16 * line);
                let a = b + corner_run(r) as i32 * line;
                let (n, large) = (2 * a + 1, 2 * a + 101);
                let (px, of) = (made_shadow(n, rp, b, made_look(true, false), line as f32), made_shadow(large, rp, b, made_look(true, false), line as f32));
                let (row, row_of) = ((n * 4) as usize, (large * 4) as usize);
                for y in 0..a as usize {
                    let w = (a * 4) as usize;
                    assert_eq!(px[y * row..y * row + w], of[y * row_of..y * row_of + w], "radius {r}, {line} px a point, row {y}");
                }
            }
            for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 3.0] {
                for (active, short) in [(true, 600), (true, 119), (false, 600)] {
                    let Some(key) = shadow_key(r, active, scale, Appearance::Light, short) else { continue };
                    // Half the window's side in the piece, in points.
                    let half = f64::from(key.width()) / 2.0 / scale - f64::from(SHADOW_REACH_MAX);
                    assert!(half >= 1.25 * f64::from(r) && half + 1.0 >= 1.25 * f64::from(r + 1), "radius {r} at {scale}: {half}");
                }
            }
        }
    }

    /// The active window's shadow is cast by a box large enough for the
    /// design's strength (T832), within the piece's bound; above that, by
    /// the largest that fits, and never by none that fitted before.
    #[test]
    fn the_active_shadow_is_cast_by_a_large_box() {
        let side = |r, active, scale, short| shadow_key(r, active, scale, Appearance::Light, short).map(|k| k.width());
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
            let whole = 2 * (f64::from(SHADOW_REACH_MAX + SHADOW_INSIDE) * scale).round() as u32 + 1;
            for r in 1..=RADIUS_MAX {
                assert_eq!(side(r, true, scale, 600), Some(whole), "radius {r} at {scale}");
            }
            assert_eq!(side(18, true, scale, 2 * SHADOW_INSIDE), Some(whole));
            assert_eq!(side(18, true, scale, 2 * SHADOW_INSIDE - 1), side(18, false, scale, 600));
        }
        assert_eq!(side(18, true, 3.0, 600), Some(SHADOW_SIDE_MAX - 1));
        for r in 1..=RADIUS_MAX {
            for scale in [2.25, 2.5, 3.0, 4.0] {
                let (active, other) = (side(r, true, scale, 600), side(r, false, scale, 600));
                assert_eq!(active.is_some(), other.is_some(), "radius {r} at {scale}");
                assert!(active >= other && active.is_none_or(|s| s % 2 == 1), "radius {r} at {scale}: {active:?} {other:?}");
            }
        }
    }

    /// The shadow's picture is drawn pixel for pixel around the window, its
    /// edges meeting it and one another, at any size of the window (T622).
    #[test]
    fn a_shadow_is_placed_by_the_pixel() {
        let (a, b, n) = (144, 104, 289);
        let shadow = Shadow { slices: nine_slices(&vec![0; (n * n * 4) as usize], n, a), a, b, around: Rectangle::default() };
        for (w, h) in [(840, 455), (81, 80), (79, 300), (30, 31), (1, 1)] {
            let g = Rectangle::new((210, 53).into(), (w, h).into());
            let placed = shadow.place(g);
            let outer = Rectangle::new((210 - b, 53 - b).into(), (w + 2 * b, h + 2 * b).into());
            let mut covered = 0i64;
            for (i, (_, src, at)) in placed.iter().enumerate() {
                assert!(outer.contains_rect(*at), "{w}x{h}: {at:?} in {outer:?}");
                assert!(placed[..i].iter().all(|(_, _, other)| !other.overlaps(*at)), "{w}x{h}: {at:?} over another");
                covered += i64::from(at.size.w) * i64::from(at.size.h);
                // One for one but along a stretch, which reads one pixel here.
                assert!(src.size.w == 1.0 || src.size.w == f64::from(at.size.w), "{w}x{h}: {src:?} to {at:?}");
                assert!(src.size.h == 1.0 || src.size.h == f64::from(at.size.h), "{w}x{h}: {src:?} to {at:?}");
            }
            // All of it but the middle, which is the window's.
            let middle = |len: i32| i64::from((len + 2 * b - 2 * a).max(0));
            assert_eq!(covered, i64::from(outer.size.w) * i64::from(outer.size.h) - middle(w) * middle(h), "{w}x{h}");
        }
    }
}
