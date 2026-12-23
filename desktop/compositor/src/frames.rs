//! Shadows and rounded corners from a window's geometry (T120 stage 2 (ii);
//! docs/window-frames.md), made from the painter's pieces (painter.rs).
//!
//! A window gets them when it has declared a corner radius (for now
//! through the check's `test_radius`: the shape protocol is stage 4), or
//! has a server frame (decorations.rs: our radius, the shadow around the
//! bar and the content, the content's bottom corners cut here), and is not
//! maximized or fullscreen. Without the painter's shadow (no painter yet,
//! or a piece refused) it has a plain shadow made in code (T329: a window is
//! never left without one).
//!
//! - **The shadow** is one picture from the painter, a nine-slice: its four
//!   corners drawn as they are, its four edges stretched, its center never
//!   drawn. The painter says how far it reaches outside the window (the
//!   piece's `b`) and how large its corners are (`a`).
//! - **The corners** (T377, T563): the window's surfaces (its subsurfaces
//!   too, not its popups) are cut to its rounded rectangle as they are drawn
//!   (render.rs, `Rounded`): the design's continuous corner at the radius in
//!   the output's pixels, anti-aliased, whatever the buffer (shared memory,
//!   dmabuf, through a viewport) and whatever the scale. Only the squares at
//!   the corners are drawn that way. On OpenGL ES in a shader, in the frame's
//!   own pass; on pixman, and on OpenGL ES if that shader does not compile,
//!   through a small picture of each corner at the output's pixels,
//!   multiplied by the same curve's coverage. The painter is not asked.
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
        },
    },
    desktop::Window,
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel,
    backend::renderer::element::solid::SolidColorBuffer,
    utils::{Logical, Physical, Point, Rectangle, Transform},
};

use crate::{
    painter::{Appearance, Key, RADIUS_MAX, SHADOW, SPINNER, SPINNER_CELL_MAX, SPINNER_COLUMNS, SPINNER_PHASES},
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

/// The shadow piece for a window of radius `r` (points), as a frame asks
/// it: a square with room for the largest reach around the radius. None
/// when it is over the piece's bound (a large radius at a large scale).
pub fn shadow_key(r: u32, active: bool, scale: f64, appearance: Appearance) -> Option<Key> {
    let px = |v: u32| (v as f64 * scale).round() as u32;
    let s120 = (scale * 120.0).round() as u32;
    let side = 2 * (px(SHADOW_REACH_MAX) + px(r)) + 1;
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
    /// Its surfaces cut to its rounded rectangle.
    pub round: Option<Round>,
    /// The dark layer of a stuck window, cut the same (with `round`):
    /// where, and its one black pixel.
    pub dim_round: Option<(Rectangle<i32, Logical>, MemoryRenderBuffer)>,
    /// A server frame's bar, its buttons and its title (decorations.rs),
    /// over the window.
    pub bar: Vec<Slice>,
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
    /// dark layer over its content, in front of its surfaces and behind its
    /// bar (a window that is not rounded; else `dim_round`).
    pub dim: Option<(Rectangle<i32, Logical>, SolidColorBuffer)>,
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
            || self.round.is_some()
            || !self.bar.is_empty()
            || self.clip.is_some()
            || self.backdrop.is_some()
            || self.dim.is_some()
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

/// A content smaller than this a side (points) gets no spinner (S7).
pub const SPINNER_MIN: i32 = 16;

/// A window cut to its rounded rectangle (render.rs, `RoundClip`): its
/// geometry (logical, absolute), its radius in points, and whether only its
/// bottom corners are round (a server frame's bar rounds its own top).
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
}

/// A window's own copies, kept between frames.
#[derive(Default)]
pub struct WinFrame {
    /// Which shadow piece the slices were cut from (its key and number).
    shadow_from: Option<(Key, u64)>,
    shadow: Vec<Piece>,
    shadow_a: i32,
    shadow_b: i32,
    /// The shadow made in code the slices hold (its radius and reach in
    /// pixels, and whether active), when there is no piece.
    shadow_made: Option<(i32, i32, bool)>,
    /// A server frame's pieces.
    pub(crate) bar: crate::decorations::BarCopies,
    /// The dark layer's buffer, kept so that it keeps its id.
    dim: Option<SolidColorBuffer>,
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
}

impl WinFrame {
    /// Its app answers again: what it kept for the stuck look goes.
    pub fn stuck_ended(&mut self) {
        self.dim = None;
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
        let windows: Vec<Window> = self.space.elements().cloned().collect();
        let mut spinning = false;
        // The spinner's phase for this frame: the clock's (the first with
        // reduced motion), the same for every window.
        self.spin.phase = if self.reduced_motion { 0 } else { ((self.start.elapsed().as_millis() % SPINNER_PERIOD_MS) * SPINNER_PHASES as u128 / SPINNER_PERIOD_MS) as u32 };
        for w in &windows {
            let Some(data) = w.user_data().get::<RefCell<WinData>>() else { continue };
            let mut frame = Frame::default();
            self.bar_prepare(w, data, &mut frame);
            let stuck = !self.answering(w);
            // A server frame: our radius, the shadow around the whole frame,
            // the content's bottom corners (the bar rounds its own top).
            // Otherwise the radius the window declared, around its content.
            let shape = match self.frame_rect(w).filter(|_| !frame.bar.is_empty()) {
                Some(f) => Some(Shape { radius: crate::decorations::FRAME_RADIUS, shadow: f, bottom_only: true }),
                // A shape object's radius (0: square, no shadow), else the
                // check's test radius.
                None => match self.shape_radius(w) {
                    Some(r) => Some(r).filter(|r| *r > 0),
                    None => data.borrow().radius,
                }
                .and_then(|radius| {
                    Some(Shape { radius, shadow: Rectangle::new(self.space.element_location(w)?, crate::shape::geometry(w).size), bottom_only: false })
                }),
            };
            data.borrow_mut().frame.drawn = 0;
            if let Some(shape) = shape {
                self.shadow_and_corners(w, data, shape, scale, &mut frame);
            }
            // A change of how it is cut shows in no element's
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
            } else if data.borrow().frame.dim.is_some() || data.borrow().frame.dim_px.is_some() {
                data.borrow_mut().frame.stuck_ended();
            }
            if frame.draws() {
                self.frame_draws.insert(crate::state::win_id(w), frame);
            }
        }
        // The pointer's cursor: its piece, and a spinner cursor's cell.
        spinning |= self.cursor_prepare(scale, s120);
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
    /// the dark layer over its content, cut as its surfaces are, and the
    /// spinner centered on it, clipped to it, none on a content under
    /// `SPINNER_MIN` a side (S7). The spinner is the one shared cell (`Spin`, S4): the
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
        {
            let mut wd = data.borrow_mut();
            let wf = &mut wd.frame;
            if frame.round.is_some() {
                // Rounded: its dark layer is cut the same (render.rs).
                wf.dim = None;
                let px = wf.dim_px.get_or_insert_with(|| MemoryRenderBuffer::from_slice(&[0, 0, 0, 255], Fourcc::Argb8888, (1, 1), 1, Transform::Normal, None));
                frame.dim_round = Some((content, px.clone()));
            } else {
                let color = [0.0, 0.0, 0.0, STUCK_DIM];
                let b = wf.dim.get_or_insert_with(|| SolidColorBuffer::new((0, 0), color));
                b.update(content.size, color);
                frame.dim = Some((content, b.clone()));
            }
        }

        // The spinner: 32 points centered on the content, clipped to it.
        // On a rounded window it is drawn only whole: centered on a content
        // of at least its size, its disc is inside the rounded body; cut by
        // a smaller one, it would reach into the cut corners (F8).
        let min = if frame.round.is_none() { SPINNER_MIN } else { SPINNER_SIDE };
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
    fn shadow_and_corners(&mut self, w: &Window, data: &RefCell<WinData>, shape: Shape, scale: f64, frame: &mut Frame) {
        let Shape { radius, shadow: around, bottom_only } = shape;
        let Some(tl) = w.toplevel() else { return };
        let full = crate::mode::mode_of(w) != crate::mode::Mode::Normal;
        let active = tl.with_pending_state(|s| s.states.contains(xdg_toplevel::State::Activated));
        if full {
            return;
        }
        let Some(loc) = self.space.element_location(w) else { return };
        let geo = crate::shape::geometry(w);
        let g = Rectangle::new(loc, geo.size);
        let r = radius.min(RADIUS_MAX).min(g.size.w.max(0) as u32 / 2).min(g.size.h.max(0) as u32 / 2);
        if r == 0 {
            return;
        }
        let px = |v: u32| (v as f64 * scale).round() as u32;
        frame.outline = Some((g, r, bottom_only));

        // The shadow: state is the radius, doubled, plus one when inactive.
        let key = shadow_key(r, active, scale, Appearance::Light);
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
                    let made = (px(r) as i32, px(MADE_SHADOW_REACH) as i32, active);
                    if wf.shadow_made != Some(made) {
                        let (rp, b, _) = made;
                        let n = 2 * (b + rp) + 1;
                        let alpha = if active { MADE_SHADOW_ALPHA.0 } else { MADE_SHADOW_ALPHA.1 };
                        wf.shadow = nine_slices(&made_shadow(n, rp, b, alpha), n, b + rp);
                        wf.shadow_a = b + rp;
                        wf.shadow_b = b;
                        wf.shadow_made = Some(made);
                        wf.shadow_from = None;
                    }
                }
            }
            let (a, b) = (wf.shadow_a, wf.shadow_b);
            frame.shadow = Some(Shadow { pieces: wf.shadow.clone(), a, b, around, reach: (b as f64 / scale).ceil() as i32 });
        }

        // The corners are cut as the surfaces are drawn (render.rs).
        data.borrow_mut().frame.drawn = r;
        frame.round = Some(Round { rect: g, radius: r, bottom_only, was: None });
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

/// A plain shadow made in code (premultiplied black), `n` pixels a side,
/// around a window whose corners have radius `r` and whose edges are `b`
/// in from the picture's: darkest at the window's edge, `alpha`, and fading
/// to nothing `b` pixels out.
fn made_shadow(n: i32, r: i32, b: i32, alpha: f32) -> Vec<u8> {
    let mut px = vec![0u8; (n * n * 4) as usize];
    let half = n as f32 / 2.0;
    // The window's rounded rectangle, centered: half its side, less the
    // radius (the rest is the corner's arc).
    let inner = half - b as f32 - r as f32;
    for y in 0..n {
        for x in 0..n {
            let (qx, qy) = ((x as f32 + 0.5 - half).abs() - inner, (y as f32 + 0.5 - half).abs() - inner);
            let d = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r as f32;
            let t = (1.0 - d.max(0.0) / b.max(1) as f32).clamp(0.0, 1.0);
            px[((y * n + x) * 4 + 3) as usize] = (alpha * t * t * 255.0).round() as u8;
        }
    }
    px
}

/// A piece of a nine-slice picture: its own buffer, its width and height.
pub type Piece = (MemoryRenderBuffer, i32, i32);

/// How many pixels a piece that is stretched has at least along the stretch, all the same: it is
/// read inside the outer two (`Shadow::placed`).
const STRETCHED_MIN: i32 = 3;

/// The eight outer pieces of a nine-slice picture of `n` pixels a side
/// with corners of `a`, each its own buffer: the corners (top-left,
/// top-right, bottom-left, bottom-right), then the edges (top, bottom,
/// left, right), which are stretched along the window.
fn nine_slices(px: &[u8], n: i32, a: i32) -> Vec<Piece> {
    let m = n - 2 * a;
    // The columns and rows of an edge: the middle's own, or its middle one again and again.
    let long = |k: i32| if m >= STRETCHED_MIN { a + k } else { a + m / 2 };
    let cut = |w: i32, h: i32, at: &dyn Fn(i32, i32) -> (i32, i32)| {
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
            let (x, y) = at(x, y);
            let i = ((y * n + x) * 4) as usize;
            out.extend_from_slice(&px[i..i + 4]);
        }
        (MemoryRenderBuffer::from_slice(&out, Fourcc::Argb8888, (w, h), 1, Transform::Normal, None), w, h)
    };
    let (far, m) = (n - a, m.max(STRETCHED_MIN));
    vec![
        cut(a, a, &|x, y| (x, y)),
        cut(a, a, &|x, y| (far + x, y)),
        cut(a, a, &|x, y| (x, far + y)),
        cut(a, a, &|x, y| (far + x, far + y)),
        cut(m, a, &|x, y| (long(x), y)),
        cut(m, a, &|x, y| (long(x), far + y)),
        cut(a, m, &|x, y| (x, long(y))),
        cut(a, m, &|x, y| (far + x, long(y))),
    ]
}

/// A window's shadow: a nine-slice picture's pieces, and what they go around.
#[derive(Clone)]
pub struct Shadow {
    pieces: Vec<Piece>,
    /// In pixels, as the painter says: a corner's side, and how far outside
    /// the window the picture begins.
    a: i32,
    b: i32,
    /// The rectangle it goes around (logical, absolute), and how far it
    /// reaches out of it at most, in points.
    around: Rectangle<i32, Logical>,
    reach: i32,
}

impl Shadow {
    /// All it covers (logical, absolute).
    pub fn bounds(&self) -> Rectangle<i32, Logical> {
        let (g, e) = (self.around, self.reach);
        let far = e.saturating_mul(2);
        Rectangle::new((g.loc.x.saturating_sub(e), g.loc.y.saturating_sub(e)).into(), (g.size.w.saturating_add(far), g.size.h.saturating_add(far)).into())
    }

    /// What it goes around, for `placed`.
    pub fn around(&self) -> Rectangle<i32, Logical> {
        self.around
    }

    /// Where its pieces go when what it goes around is at `g`, in the
    /// output's pixels: each with the part of it that is read. A corner is
    /// drawn pixel for pixel, whatever the scale, and an edge is stretched
    /// along the window only, between two corners, and read a pixel inside
    /// its ends: so neither is blended with its neighbor pixels, nor, on
    /// pixman, with the clear outside a picture, and they meet with no step
    /// (T795). A window so small that its corners leave no room has no edge.
    pub fn placed(&self, g: Rectangle<i32, Physical>) -> impl Iterator<Item = (&MemoryRenderBuffer, Rectangle<f64, Logical>, Rectangle<i32, Physical>)> {
        let (a, b) = (self.a, self.b);
        let (l, t) = (g.loc.x.saturating_sub(b), g.loc.y.saturating_sub(b));
        // The far corners' places, and what is between the two of a side.
        let far = |at: i32, size: i32| at.saturating_add(size).saturating_add(b).saturating_sub(a);
        let (r, btm) = (far(g.loc.x, g.size.w), far(g.loc.y, g.size.h));
        let (x, y) = (l.saturating_add(a), t.saturating_add(a));
        let (w, h) = (r.saturating_sub(x), btm.saturating_sub(y));
        let places = [(l, t, a, a), (r, t, a, a), (l, btm, a, a), (r, btm, a, a), (x, t, w, a), (x, btm, w, a), (l, y, a, h), (r, y, a, h)];
        self.pieces.iter().zip(places).enumerate().filter(|(_, (_, (_, _, w, h)))| *w > 0 && *h > 0).map(|(i, ((buf, pw, ph), (x, y, w, h)))| {
            let (pw, ph) = (*pw as f64, *ph as f64);
            let src = match i {
                0..=3 => Rectangle::from_size((pw, ph).into()),
                4 | 5 => Rectangle::new((1.0, 0.0).into(), (pw - 2.0, ph).into()),
                _ => Rectangle::new((0.0, 1.0).into(), (pw, ph - 2.0).into()),
            };
            (buf, src, Rectangle::new((x, y).into(), (w, h).into()))
        })
    }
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
    use super::{Shadow, nine_slices, place};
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

    /// A shadow's pieces lie on the output's pixels: each corner at its own
    /// size, each edge exactly between two corners, the picture `b` pixels
    /// out of the window on every side, for corners of any size (T795).
    #[test]
    fn a_shadow_is_placed_by_the_pixel() {
        for (n, a, b) in [(195, 97, 74), (31, 15, 12), (32, 15, 12), (40, 15, 9)] {
            let px = vec![0u8; (n * n * 4) as usize];
            let s = Shadow { pieces: nine_slices(&px, n, a), a, b, around: Rectangle::default(), reach: 0 };
            let g = Rectangle::new((101, -7).into(), (333, 251).into());
            let at: Vec<_> = s.placed(g).map(|(_, _, at)| at).collect();
            assert_eq!(at.len(), 8);
            let outer = at.iter().copied().reduce(|p, q| p.merge(q)).unwrap();
            assert_eq!(outer, Rectangle::new((101 - b, -7 - b).into(), (333 + 2 * b, 251 + 2 * b).into()));
            assert!(at[..4].iter().all(|c| c.size.w == a && c.size.h == a));
            // The eight and the middle they leave are the whole, each pixel once.
            let area = |r: &Rectangle<i32, smithay::utils::Physical>| r.size.w as i64 * r.size.h as i64;
            let middle = (outer.size.w - 2 * a) as i64 * (outer.size.h - 2 * a) as i64;
            assert_eq!(at.iter().map(area).sum::<i64>() + middle, area(&outer));
            assert!(at.iter().enumerate().all(|(i, p)| at[i + 1..].iter().all(|q| !p.overlaps(*q))));
            // Read inside its ends: at least a pixel of the piece on each side of what is read.
            for (i, (_, src, _)) in s.placed(g).enumerate().skip(4) {
                let ((from, long), (_, w, h)) = (if i < 6 { (src.loc.x, src.size.w) } else { (src.loc.y, src.size.h) }, &s.pieces[i]);
                let whole = f64::from(if i < 6 { *w } else { *h });
                assert!(from >= 1.0 && long >= 1.0 && from + long <= whole - 1.0, "{n} {a}: piece {i} read from {from}, {long} of {whole}");
            }
        }
        // A window its corners leave no room between: the corners alone.
        let s = Shadow { pieces: nine_slices(&[0u8; 31 * 31 * 4], 31, 15), a: 15, b: 5, around: Rectangle::default(), reach: 0 };
        assert_eq!(s.placed(Rectangle::from_size((20, 20).into())).count(), 4);
        // At the numbers' ends.
        for g in [Rectangle::new((i32::MAX, i32::MIN).into(), (i32::MAX, i32::MAX).into()), Rectangle::new((i32::MIN, i32::MAX).into(), (5, 5).into())] {
            assert!(s.placed(g).all(|(_, _, at)| at.size.w > 0 && at.size.h > 0));
        }
    }
}
