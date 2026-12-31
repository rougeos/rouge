//! Shadows and rounded corners from a window's geometry (T120 stage 2 (ii);
//! docs/window-frames.md), made from the painter's pieces (painter.rs).
//!
//! A window gets them when it draws its own frame (decorations.rs,
//! `own_frame_radius`; T2535), has declared a corner radius (for now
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
//! - **The rim** (T828), the light line just inside the edge: another
//!   nine-slice from the painter, placed by the same code around the whole
//!   window, in front of its bar and its surfaces. Only for a server frame:
//!   a window that draws its own header draws its own line.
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
//! The damage tracker follows an element by its id, so no two of a frame have the same one. A window
//! has its own copy of what it draws, and with it that buffer's id. A shadow's picture is shared by the
//! windows that want the same one (`SlicedPictures`), and so is a rim's, so each window has ids of its own for its parts.

use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            element::{Id, memory::MemoryRenderBuffer},
        },
    },
    desktop::Window,
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel,
    backend::renderer::element::solid::SolidColorBuffer,
    utils::{Logical, Physical, Point, Rectangle, Size, Transform},
};

use crate::{
    painter::{Appearance, Key, Piece, RADIUS_MAX, RIM, SHADOW, SHADOW_SIDE_MAX, SPINNER, SPINNER_CELL_MAX, SPINNER_COLUMNS, SPINNER_PHASES},
    screens::ScreenId,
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

/// The rim made in code, when there is no piece: how wide it is, in points,
/// and its color in light and in dark (red, green, blue and alpha). The
/// design's `--color-window-rim` and the window frame's ring
/// (windowFrame.tsx); `window-outline.test.mjs` in the kit keeps them equal.
const MADE_RIM_WIDTH: f32 = 0.5;
const MADE_RIM: [u8; 4] = [255, 255, 255, 230];
const MADE_RIM_DARK: [u8; 4] = [255, 255, 255, 51];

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
/// curve in it (23 points) it had half the design's strength beside the
/// window. With this much it is within 2 of 255 (T832). The other windows'
/// shadow, blurred 17 points, needs no more than the curve.
const SHADOW_INSIDE: u32 = 60;

/// Room past the reach, in points, for the end of the active window's blur:
/// at the reach 2% of its strength is left, and the picture ended there in a
/// faint straight line below the window (T832). The painter says how much of
/// it the picture takes.
const SHADOW_FADE: u32 = 8;

/// The shadow piece for a window of radius `r` (points) whose shorter side
/// is `short`, as a frame asks it: a square with room for the largest reach
/// around the corners' curves, and for the active window's `SHADOW_INSIDE`
/// and `SHADOW_FADE`, or what fits of them in the piece's bound (all of both
/// up to scale 2). A window too small for two such corners is asked the
/// curve's: they would be cut where they meet, and the shadow, stronger
/// below than above, would show a step there. None when even the curve is
/// over the bound (a large radius at a large scale).
pub fn shadow_key(r: u32, active: bool, scale: f64, appearance: Appearance, short: u32) -> Option<Key> {
    let px = |v: u32| (v as f64 * scale).round() as u32;
    let s120 = (scale * 120.0).round() as u32;
    // Odd: the picture's one middle pixel is what is stretched.
    let side = |inside: u32| 2 * px(SHADOW_REACH_MAX + inside) + 1;
    let curve = side(corner_run(r));
    let side = if active && short >= 2 * SHADOW_INSIDE { side(SHADOW_INSIDE + SHADOW_FADE).min((SHADOW_SIDE_MAX - 1) | 1).max(curve) } else { curve };
    Key::new(SHADOW, (r << 1) | u32::from(!active), side, side, s120, appearance, "")
}

/// The rim piece for a window of radius `r` (points): a square just large
/// enough for the corners' curves. None when that is over the bound.
pub fn rim_key(r: u32, scale: f64, appearance: Appearance) -> Option<Key> {
    let side = 2 * (f64::from(corner_run(r)) * scale).round() as u32 + 1;
    Key::new(RIM, r, side, side, (scale * 120.0).round() as u32, appearance, "")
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
    pub shadow: Option<NineSlice>,
    /// The light line just inside a server frame's edge, in front of its bar
    /// and its surfaces.
    pub rim: Option<NineSlice>,
    /// Its surfaces cut to its rounded rectangle.
    pub round: Option<Round>,
    /// The dark layer of a stuck window, cut the same (with `round`):
    /// where, and its one black pixel.
    pub dim_round: Option<(Rectangle<i32, Logical>, MemoryRenderBuffer)>,
    /// A server frame's buttons and its title (decorations.rs), or a shaped
    /// window's controls, over the window.
    pub bar: Vec<Slice>,
    /// What a server frame's bar is behind them.
    pub ground: Option<Ground>,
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
    /// Its spinner, in front of the dark layer, and how strong it is.
    pub spinner: Option<(Slice, f32)>,
    /// Its rounded outline, on either renderer (logical, absolute; the
    /// radius in points; only the bottom corners round): what its material
    /// is cut by (blur.rs).
    pub outline: Option<(Rectangle<i32, Logical>, u32, bool)>,
}

/// The ground of a server frame's bar: our own windows' (T828), so the
/// renderer draws it as it draws their material, by the same code (blur.rs,
/// fill.rs).
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    /// The bar (logical, absolute).
    pub bar: Rectangle<i32, Logical>,
    /// The whole frame's rounded outline, which cuts it: its rectangle and
    /// its radius in points. None: square.
    pub outline: Option<(Rectangle<i32, Logical>, u32)>,
    pub is_dark: bool,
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
            || self.ground.is_some()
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
/// timers are armed.
#[derive(Default)]
pub struct Spin {
    copy: Option<SpinCopy>,
    /// The pointer's own cell (a spinner cursor's; cursor.rs), apart from
    /// the windows' so that neither size replaces the other each frame.
    cursor_copy: Option<SpinCopy>,
    /// The phase of the frame being prepared (read once a frame).
    phase: u32,
    /// The screens whose next frame a timer asks for, a bit each.
    pub timers: u8,
}

/// The shared cell: its buffer, its side in pixels, and the sheet and
/// phase last tried in it (None: no sheet), with whether that copy was
/// made (false: the still ring is in it).
type SpinCopy = (MemoryRenderBuffer, i32, Option<(Option<(u64, u32)>, bool)>);

/// A content smaller than this a side (points) gets no spinner (S7).
pub const SPINNER_MIN: i32 = 16;

/// A window cut to its rounded rectangle (render.rs, `RoundClip`): its
/// geometry (logical, absolute), its radius in points, and whether only its
/// bottom corners are round (a server frame's top ones are its bar's).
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
/// server frame's top ones are its bar's).
pub struct Shape {
    pub radius: u32,
    pub shadow: Rectangle<i32, Logical>,
    pub bottom_only: bool,
}

/// How a window is cut: its corners' radius, whether only the bottom ones, and the rectangle
/// relative to the window.
pub type Cut = (u32, bool, Rectangle<i32, Logical>);

/// A window's own copies, kept between frames.
#[derive(Default)]
pub struct WinFrame {
    /// Its shadow and its rim, each with the ids of its parts here: new ones with another picture, which
    /// is then drawn whole.
    shadow: Kept,
    rim: Kept,
    /// A server frame's pieces.
    pub(crate) bar: crate::decorations::BarCopies,
    /// The dark layer's buffer, kept so that it keeps its id.
    dim: Option<SolidColorBuffer>,
    /// A rounded window's dark layer: one black pixel, stretched.
    dim_px: Option<MemoryRenderBuffer>,
    /// Its spinner, there or on its way. None: none is seen.
    ring: Option<Ring>,
    /// How it is cut in the frame being prepared: a change against what a screen last showed is
    /// drawn in full. A picture or a timing pass prepares a frame that no screen's damage tracker
    /// ever sees, so what a screen last showed is moved on only after that screen's frame
    /// (`frames_shown`).
    round_now: Option<Cut>,
    /// The radius its corners were drawn with in the last frame (0:
    /// square), for the control socket's `radius_drawn`.
    pub drawn: u32,
}

/// The spinner over a window whose app is not answering, since it came or began to go (T1936). With
/// reduced motion it does not turn, and has one fade each way, in its place; else it is there, and
/// gone, at once.
#[derive(Clone, Copy, Debug)]
struct Ring {
    is_going: bool,
    since: Instant,
    /// How strong it was then.
    from: f64,
}

impl Ring {
    /// How strong it is `t` after that.
    fn strength(self, t: Duration) -> f64 {
        let left = crate::leaving::faded(t.as_secs_f64());
        if self.is_going { self.from * left } else { 1.0 - (1.0 - self.from) * left }
    }

    fn now(self) -> f64 {
        self.strength(self.since.elapsed())
    }
}

/// A window's own hold on a picture that is shared, and the ids of its parts in this window.
type Kept = Option<(Rc<SlicedPicture>, Rc<[Id]>)>;

/// All that the pixels of a picture around a window come from.
#[derive(Clone, PartialEq)]
enum Source {
    /// The painter's piece: its key and number.
    Piece(Key, u64),
    /// The shadow made in code, when there is no piece: its radius in points, the scale's bits, whether
    /// active, and whether dark.
    Shadow(u32, u64, bool, bool),
    /// The rim made in code: its radius in points, the scale's bits, and whether dark.
    Rim(u32, u64, bool),
}

/// A nine-slice picture before it is cut: its pixels, its side, how far in its corners run (`a`) and the
/// window's edges are (`b`), all in pixels.
struct Picture {
    px: Vec<u8>,
    n: i32,
    a: i32,
    b: i32,
}

/// A nine-slice picture, cut.
pub struct SlicedPicture {
    of: Source,
    slices: Vec<(MemoryRenderBuffer, i32, i32)>,
    /// How far in its corners run, and the window's edges are, in pixels.
    a: i32,
    b: i32,
}

/// The pictures that shadows and rims were drawn with last, the latest first. To make a shadow's takes a
/// good part of a frame's time, and a window that gets or loses the keyboard wants another (T629). One
/// that is dropped here stays with the windows that draw it.
#[derive(Default)]
pub struct SlicedPictures(Vec<Rc<SlicedPicture>>);

impl SlicedPictures {
    /// The shadow of both states of a window and its rim, in light and dark, at two scales. At scale 2 a
    /// shadow takes up to 1 MB.
    const KEPT: usize = 12;

    /// The picture of that source, by `make` if it is not kept.
    fn get(&mut self, of: &Source, make: impl FnOnce() -> Picture) -> Rc<SlicedPicture> {
        let picture = match self.0.iter().position(|p| p.of == *of) {
            Some(i) => self.0.remove(i),
            None => {
                let Picture { px, n, a, b } = make();
                Rc::new(SlicedPicture { of: of.clone(), slices: nine_slices(&px, n, a), a, b })
            }
        };
        self.0.insert(0, picture.clone());
        self.0.truncate(Self::KEPT);
        picture
    }
}

impl WinFrame {
    /// Its app answers again, or its picture goes: what it kept for the stuck look goes, its spinner
    /// by a fade where motion is reduced.
    pub fn stuck_ended(&mut self, is_reduced: bool) {
        self.dim = None;
        self.dim_px = None;
        if !is_reduced {
            self.ring = None;
        } else if let Some(r) = self.ring.filter(|r| !r.is_going) {
            self.ring = Some(Ring { is_going: true, since: Instant::now(), from: r.now() });
        }
    }
}

impl Comp {
    /// Build each framed window's frame for the next picture of `screen`, at
    /// `scale` (before each frame; asks the painter for what is missing).
    pub fn frames_prepare(&mut self, screen: ScreenId, scale: f64) {
        // (A picture made here of a popup that just went is the screen's already: its window was
        // in the last frame.)
        self.ways_prepare(screen);
        self.leaving_prepare();
        if !std::mem::take(&mut self.screens[screen].is_marked) {
            self.mark_windows(screen);
        }
        self.entering_prepare(screen);
        self.frame_draws.clear();
        let s120 = (scale * 120.0).round() as u32;
        // Front to back, and the pointer before them: past the number of
        // pieces the painter is asked for (painter.rs, `WANTED_MAX`), those
        // furthest behind go without (T867). What is drawn over what is not
        // decided here (render.rs).
        let windows: Vec<Window> = self.windows_shown(screen).rev().cloned().collect();
        self.screens[screen].frames.windows = windows.len();
        // The spinner's phase for this frame: the clock's (the first with
        // reduced motion), the same for every window.
        self.spin.phase = if self.reduced_motion { 0 } else { ((self.start.elapsed().as_millis() % SPINNER_PERIOD_MS) * SPINNER_PHASES as u128 / SPINNER_PERIOD_MS) as u32 };
        // The pointer's cursor: its piece, and a spinner cursor's cell.
        let mut spinning = self.cursor_prepare(screen, scale, s120);
        for w in &windows {
            let Some(data) = w.user_data().get::<RefCell<WinData>>() else { continue };
            let mut frame = Frame::default();
            self.bar_prepare(w, data, &mut frame);
            // One that shows it by itself is not shown stuck twice (T662).
            let stuck = !self.answering(w) && !self.shows_not_answering(w);
            // A server frame: our radius, the shadow around the whole frame,
            // the content's bottom corners (the bar's ground is cut at the
            // top). Otherwise the radius the window declared, around its content.
            let shape = match self.frame_rect(w).map(|f| Rectangle::new(f.loc + self.space.slide(w), f.size)).filter(|_| frame.ground.is_some()) {
                Some(f) => Some(Shape { radius: crate::decorations::FRAME_RADIUS, shadow: f, bottom_only: true }),
                // A shape object's radius (0: square, no shadow), else the
                // check's test radius, else ours for a frame of its own.
                None => match self.shape_radius(w) {
                    Some(r) => Some(r).filter(|r| *r > 0),
                    None => data.borrow().radius.or_else(|| self.own_frame_radius(w)),
                }
                .and_then(|radius| {
                    Some(Shape { radius, shadow: Rectangle::new(self.space.drawn_location(w)?, crate::shape::geometry(w).size), bottom_only: false })
                }),
            };
            data.borrow_mut().frame.drawn = 0;
            if let Some(shape) = shape {
                self.shadow_and_corners(w, data, shape, screen, scale, &mut frame);
            }
            // A change of how it is cut shows in no element's
            // own damage (the same surfaces, the same commits): its old and
            // new corners are damaged (render.rs, `Rounded`), the rectangle
            // kept relative to the window. A window that starts or stops
            // being cut is drawn in full (its elements are not `Rounded`
            // on both sides of the change).
            if let Some(loc) = self.space.drawn_location(w) {
                let rel = |rect: Rectangle<i32, Logical>, d: Point<i32, Logical>| Rectangle::new(rect.loc + d, rect.size);
                let round_now = frame.round.map(|r| (r.radius, r.bottom_only, rel(r.rect, Point::default() - loc)));
                let shown = self.screens[screen].round_shown.get(&crate::state::win_id(w)).copied();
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
            spinning |= self.stuck_prepare(w, data, screen, scale, &mut frame, stuck);
            if frame.draws() {
                self.frame_draws.insert(crate::state::win_id(w), frame);
            }
        }
        // The spinner turns: the next frame is asked for, by a timer of
        // its own (asking from here would be undone by the frame being
        // drawn); never while nothing is spinning.
        if spinning && self.spin.timers & screen.bit() == 0 {
            let wait = self.frame_duration(screen);
            let timer = smithay::reexports::calloop::timer::Timer::from_duration(wait);
            let set = self.handle.insert_source(timer, move |_, _, state| {
                state.spin.timers &= !screen.bit();
                state.schedule_redraw_on(screen.bit());
                smithay::reexports::calloop::timer::TimeoutAction::Drop
            });
            if set.is_ok() {
                self.spin.timers |= screen.bit();
            }
        }
    }

    /// A window's spinner in this frame: how strong it is, and whether the next frame's is another.
    fn ring_prepare(&self, wf: &mut WinFrame, is_stuck: bool) -> Option<(f32, bool)> {
        if is_stuck && wf.ring.is_none_or(|r| r.is_going) {
            let from = if self.reduced_motion { wf.ring.map_or(0.0, Ring::now) } else { 1.0 };
            wf.ring = Some(Ring { is_going: false, since: Instant::now(), from });
        } else if !is_stuck && (wf.dim.is_some() || wf.dim_px.is_some() || wf.ring.is_some_and(|r| !r.is_going)) {
            wf.stuck_ended(self.reduced_motion);
        }
        let ring = wf.ring?;
        let held = if ring.is_going { self.leaving.held } else { self.entering.held };
        let strength = ring.strength(held.unwrap_or_else(|| ring.since.elapsed()));
        if ring.is_going && strength <= 0.0 {
            wf.ring = None;
            return None;
        }
        Some((strength as f32, held.is_none() && (ring.is_going || strength < 1.0)))
    }

    /// A window whose app is not answering (D202; docs/window-frames.md):
    /// the dark layer over its content, cut as its surfaces are, and the
    /// spinner centered on it, clipped to it, none on a content under
    /// `SPINNER_MIN` a side (S7). The spinner is the one shared cell (`Spin`, S4): the
    /// painter's sheet, the phase by the clock, copied at most once a
    /// frame whatever the number of windows; the still ring drawn in code
    /// when there is no sheet. Nothing here waits on the painter, and
    /// nothing looks at other windows (S5). True if this window's spinner
    /// turns: a sheet, motion not reduced, and the spinner on `screen`; or
    /// if it fades there. One that answers again (`is_stuck` false) has
    /// what is left of its spinner alone (`ring_prepare`), any other
    /// nothing.
    fn stuck_prepare(&mut self, w: &Window, data: &RefCell<WinData>, screen: ScreenId, scale: f64, frame: &mut Frame, is_stuck: bool) -> bool {
        let ring = self.ring_prepare(&mut data.borrow_mut().frame, is_stuck);
        if !is_stuck && ring.is_none() {
            return false;
        }
        let Some(loc) = self.space.drawn_location(w) else { return false };
        let content = Rectangle::new(loc + frame.offset, crate::shape::geometry(w).size);
        let content = match frame.clip {
            Some(c) => content.intersection(c),
            None => Some(content),
        };
        let Some(content) = content.filter(|c| !c.is_empty()) else { return false };
        if is_stuck {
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
        let Some((strength, is_fading)) = ring else { return false };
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
        let is_here = self.space.output_geometry(&self.screens[screen].output).is_some_and(|area| area.overlaps(shown));
        let Some((buf, sheet)) = self.spinner_cell(screen, false, side, (scale * 120.0).round() as u32) else { return false };
        // The part of the cell shown, in its pixels.
        let k = side as f64 / SPINNER_SIDE as f64;
        let src = Rectangle::<f64, Logical>::new(
            ((shown.loc.x - at.loc.x) as f64 * k, (shown.loc.y - at.loc.y) as f64 * k).into(),
            (shown.size.w as f64 * k, shown.size.h as f64 * k).into(),
        );
        frame.spinner = Some(((buf, src, shown), strength));
        is_here && (is_fading || (sheet && !self.reduced_motion))
    }

    /// The shared spinner cell for this frame, `side` pixels: copied from
    /// the sheet when the frame's phase or the sheet changes, so once a
    /// frame at most; the still ring when there is no sheet. True with it:
    /// whether a sheet is drawn.
    /// `pointer`: the pointer's own cell, not the windows'.
    pub(crate) fn spinner_cell(&mut self, screen: ScreenId, pointer: bool, side: u32, s120: u32) -> Option<(MemoryRenderBuffer, bool)> {
        let phase = self.spin.phase;
        // The pointer's has its dark disc (state 0); over a window it is the bare ring (state 1).
        let key = Key::new(SPINNER, u32::from(!pointer), side * SPINNER_COLUMNS, side * SPINNER_COLUMNS, s120, Appearance::Light, "")?;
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
                    still_ring(dst, n, pointer);
                }
                Ok(vec![Rectangle::from_size((n, n).into())])
            });
            *holds = Some((want, copied));
            self.screens[screen].frames.spinner_copies += 1;
        }
        let drawn = holds.is_some_and(|(_, copied)| copied);
        Some((buf.clone(), drawn))
    }

    /// A rounded window's shadow and corners, and a server frame's rim.
    fn shadow_and_corners(&mut self, w: &Window, data: &RefCell<WinData>, shape: Shape, screen: ScreenId, scale: f64, frame: &mut Frame) {
        let Shape { radius, shadow: around, bottom_only } = shape;
        let Some(tl) = w.toplevel() else { return };
        let full = crate::mode::mode_of(w) != crate::mode::Mode::Normal;
        let active = tl.with_pending_state(|s| s.states.contains(xdg_toplevel::State::Activated));
        if full {
            return;
        }
        let Some(loc) = self.space.drawn_location(w) else { return };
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
        let appearance = self.appearance(w);
        let key = shadow_key(r, active, scale, appearance, around.size.w.min(around.size.h).max(0) as u32);
        let dark = appearance == Appearance::Dark;
        frame.shadow = Some(self.nine_slice(screen, key, &mut data.borrow_mut().frame.shadow, Source::Shadow(r, scale.to_bits(), active, dark), around, |piece, n| match piece {
            Some(p) => {
                let a = p.a.clamp(1, (n - 1) / 2);
                let b = p.b.clamp(0, a);
                let mut px = p.px().unwrap_or_default().to_vec();
                clear_under(&mut px, n, f64::from(r) * scale, b);
                Picture { px, n, a, b }
            }
            None => {
                let (a, b) = (px(MADE_SHADOW_REACH + corner_run(r)) as i32, px(MADE_SHADOW_REACH) as i32);
                let n = 2 * a + 1;
                Picture { px: made_shadow(n, px(r) as i32, b, made_look(active, dark), scale as f32), n, a, b }
            }
        }));

        if let Some(ground) = &mut frame.ground {
            ground.outline = Some((around, r));
        }
        // The rim, the same with the keyboard and without it: around the
        // same rectangle, its picture's edges on the window's own.
        if bottom_only {
            let key = rim_key(r, scale, appearance);
            frame.rim = Some(self.nine_slice(screen, key, &mut data.borrow_mut().frame.rim, Source::Rim(r, scale.to_bits(), dark), around, |piece, n| match piece {
                Some(p) => Picture { px: p.px().unwrap_or_default().to_vec(), n, a: (n - 1) / 2, b: 0 },
                None => {
                    let a = px(corner_run(r)) as i32;
                    let n = 2 * a + 1;
                    Picture { px: made_rim(n, f64::from(r) * scale, rim_width(scale), if dark { MADE_RIM_DARK } else { MADE_RIM }), n, a, b: 0 }
                }
            }));
        }

        let r = fit(g.size);
        if r == 0 {
            return;
        }
        frame.outline = Some((g, r, bottom_only));
        // The corners are cut as the surfaces are drawn (render.rs).
        data.borrow_mut().frame.drawn = r;
        frame.round = Some(Round { rect: g, radius: r, bottom_only, was: None });
    }

    /// One of a window's nine-slice pictures for this frame, asked of the
    /// painter by its key. `picture` makes it from the piece (with its side
    /// in pixels), or in code while there is none (none yet, no painter, or
    /// refused), which `code` names; neither when a window has it already.
    #[allow(clippy::too_many_arguments)]
    fn nine_slice(&mut self, screen: ScreenId, key: Option<Key>, kept: &mut Kept, code: Source, around: Rectangle<i32, Logical>, picture: impl FnOnce(Option<&Piece>, i32) -> Picture) -> NineSlice {
        if let Some(key) = &key {
            self.painter.want(key);
        }
        let piece = key.and_then(|k| Some((self.painter.current(&k)?, k)));
        let (piece, n, of) = match piece {
            Some((p, key)) => (Some(p), key.width() as i32, Source::Piece(key, p.number)),
            None => (None, 0, code),
        };
        let (picture, ids) = match kept.take().filter(|(p, _)| p.of == of) {
            Some(had) => had,
            None => {
                let frames = &mut self.screens[screen].frames;
                let picture = self.sliced.get(&of, || {
                    frames.sliced_made += 1;
                    picture(piece, n)
                });
                let ids = picture.slices.iter().map(|_| Id::new()).collect();
                (picture, ids)
            }
        };
        *kept = Some((picture.clone(), ids.clone()));
        NineSlice { picture, ids, around }
    }
}

impl Comp {
    /// After a frame drawn on a screen: how each window was cut in it is
    /// what the screen's next change is measured from.
    pub fn frames_shown(&mut self, screen: ScreenId) {
        let mut shown = std::mem::take(&mut self.screens[screen].round_shown);
        shown.clear();
        for w in self.windows_shown(screen) {
            if let Some(d) = w.user_data().get::<RefCell<WinData>>() {
                let d = d.borrow();
                if let Some(cut) = d.frame.round_now {
                    shown.insert(d.id, cut);
                }
            }
        }
        self.screens[screen].round_shown = shown;
    }
}

/// How far a pixel of a shadow's picture is from the edge of the window it
/// goes around, less than 0 inside: a picture of `n` pixels a side, the
/// window's edges `b` in from its own, its continuous corners of radius `r`.
fn from_window(n: i32, r: f64, b: i32) -> impl Fn(i32, i32) -> f32 {
    // The window's rounded rectangle, centered: half its side.
    let half = f64::from(n) / 2.0;
    let side = half - f64::from(b);
    move |x, y| crate::corners::sd_continuous(f64::from(x) + 0.5 - half, f64::from(y) + 0.5 - half, side, side, r) as f32
}

/// Up to this far from its edge, the window covers the whole pixel. No shadow
/// is drawn there: a see-through window would show it, in a band as wide as the
/// corners' curves (T1021). A pixel it covers in part, on a curve, keeps the
/// shadow that is seen beside the window there.
const COVERED: f32 = -0.5;

/// The painter's shadow, cleared where the window covers the whole pixel: it
/// is cast by a box with no fill, and is painted under it too.
fn clear_under(px: &mut [u8], n: i32, r: f64, b: i32) {
    let from_edge = from_window(n, r, b);
    for y in b..n - b {
        for x in b..n - b {
            if from_edge(x, y) <= COVERED {
                let i = ((y * n + x) * 4) as usize;
                px[i..i + 4].fill(0);
            }
        }
    }
}

/// A plain shadow made in code (premultiplied), `n` pixels a side, around a
/// window whose continuous corners have radius `r` and whose edges are `b` in
/// from the picture's: darkest at the window's edge and fading to nothing `b`
/// pixels out, with a line `line` pixels wide over it just outside the edge.
/// Clear where the window covers the whole pixel ([`COVERED`]).
/// `look`: how dark it is at the edge, and the line's color ([`made_look`]).
fn made_shadow(n: i32, r: i32, b: i32, look: (f32, [u8; 4]), line: f32) -> Vec<u8> {
    let mut px = vec![0u8; (n * n * 4) as usize];
    let (alpha, [red, green, blue, opacity]) = look;
    let from_edge = from_window(n, f64::from(r), b);
    for y in 0..n {
        for x in 0..n {
            let d = from_edge(x, y);
            if d <= COVERED {
                continue;
            }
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

/// How wide the rim made in code is, in pixels: whole ones, as the painter's
/// renderer draws a line, and one at least.
fn rim_width(scale: f64) -> f32 {
    (MADE_RIM_WIDTH * scale as f32).round().max(1.0)
}

/// The rim made in code (premultiplied), `n` pixels a side: a line of a color,
/// `width` pixels wide, just inside the edge of a window whose continuous
/// corners have radius `r`, the window's edges the picture's.
fn made_rim(n: i32, r: f64, width: f32, color: [u8; 4]) -> Vec<u8> {
    let mut px = vec![0u8; (n * n * 4) as usize];
    let [red, green, blue, opacity] = color;
    let from_edge = from_window(n, r, 0);
    for y in 0..n {
        for x in 0..n {
            let d = from_edge(x, y);
            // How much of the pixel the line covers.
            let covered = (0.5 - d).clamp(0.0, 1.0) * (d + width + 0.5).clamp(0.0, 1.0);
            let over = covered * f32::from(opacity) / 255.0;
            let i = ((y * n + x) * 4) as usize;
            for (to, c) in px[i..i + 4].iter_mut().zip([blue, green, red, 255]) {
                *to = (f32::from(c) * over).round() as u8;
            }
        }
    }
    px
}

/// The eight outer slices of a nine-slice picture of `n` pixels a side
/// with corners of `a`, each its own buffer: the corners (top-left,
/// top-right, bottom-left, bottom-right), then the edges (top, bottom,
/// left, right). Each with its width and height. An edge is three pixels
/// along the window at least, its middle one again where the picture has
/// fewer: it is read a pixel inside its ends (`NineSlice::place`). Across
/// the window's side it is only as deep as there is something to draw: what
/// is clear toward the window, all along it, is left out.
fn nine_slices(px: &[u8], n: i32, a: i32) -> Vec<(MemoryRenderBuffer, i32, i32)> {
    let m = n - 2 * a;
    // The picture's columns, and its rows, that each part is made of.
    let near: Vec<i32> = (0..a).collect();
    let far: Vec<i32> = (n - a..n).collect();
    let middle: Vec<i32> = if m >= 3 { (a..n - a).collect() } else { vec![a + m / 2; 3] };
    // How deep an edge is, one pixel at least: `at` is the place of its
    // pixel this far along it and this deep.
    let is_clear = |(x, y): (i32, i32)| px[((y * n + x) * 4 + 3) as usize] == 0;
    let depth = |at: &dyn Fn(i32, i32) -> (i32, i32)| (1..a).rev().find(|deep| middle.iter().any(|along| !is_clear(at(*along, *deep)))).map_or(1, |deep| deep + 1);
    let top: Vec<i32> = (0..depth(&|along, deep| (along, deep))).collect();
    let bottom: Vec<i32> = (n - depth(&|along, deep| (along, n - 1 - deep))..n).collect();
    let left: Vec<i32> = (0..depth(&|along, deep| (deep, along))).collect();
    let right: Vec<i32> = (n - depth(&|along, deep| (n - 1 - deep, along))..n).collect();
    let cut = |xs: &[i32], ys: &[i32]| {
        let mut out = Vec::with_capacity(xs.len() * ys.len() * 4);
        for (y, x) in ys.iter().flat_map(|y| xs.iter().map(move |x| (y, x))) {
            let i = ((y * n + x) * 4) as usize;
            out.extend_from_slice(&px[i..i + 4]);
        }
        let (w, h) = (xs.len() as i32, ys.len() as i32);
        (MemoryRenderBuffer::from_slice(&out, Fourcc::Argb8888, (w, h), 1, Transform::Normal, None), w, h)
    };
    vec![
        cut(&near, &near),
        cut(&far, &near),
        cut(&near, &far),
        cut(&far, &far),
        cut(&middle, &top),
        cut(&middle, &bottom),
        cut(&left, &middle),
        cut(&right, &middle),
    ]
}

/// One part of a nine-slice to draw: its buffer, its id in this window, the
/// part of the buffer that is read (in its pixels), and where on the output.
pub type PlacedSlice = (MemoryRenderBuffer, Id, Rectangle<f64, Logical>, Rectangle<i32, Physical>);

/// A picture drawn around a window (its shadow, its rim): the picture, made
/// for the scale the scene is composed at, the ids of its parts, and the
/// rectangle it goes around (logical, absolute).
#[derive(Clone)]
pub struct NineSlice {
    picture: Rc<SlicedPicture>,
    ids: Rc<[Id]>,
    pub around: Rectangle<i32, Logical>,
}

impl NineSlice {
    /// What it covers, in points, rounded outward.
    pub fn bounds(&self, scale: f64) -> Rectangle<i32, Logical> {
        let e = (f64::from(self.picture.b) / scale).ceil() as i32;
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
        let SlicedPicture { slices, a, b, .. } = &*self.picture;
        // The first corner, the edge and the last corner along one side:
        // where each is, and its length.
        let along = |at: i32, len: i32| {
            let (at, whole) = (at.saturating_sub(*b), len.saturating_add(2 * b));
            let first = (whole / 2).min(*a);
            let last = (whole - first).min(*a);
            [(at, first), (at.saturating_add(first), whole - first - last), (at.saturating_add(whole - last), last)]
        };
        let (xs, ys) = (along(g.loc.x, g.size.w), along(g.loc.y, g.size.h));
        // In `nine_slices`' order: which part it is along each side.
        const PARTS: [(usize, usize); 8] = [(0, 0), (2, 0), (0, 2), (2, 2), (1, 0), (1, 2), (0, 1), (2, 1)];
        // Of one slice, `n` pixels long along that side: where it is read
        // from, how much of it, where that is drawn, and its length there.
        // What is at the window's near or far side keeps to that side's end,
        // pixel for pixel. A stretched edge is read a pixel inside its ends
        // along the stretch, so that filtering does not blend in the clear
        // outside (pixman): the edge then meets the corners with no step
        // (T795).
        let read = |part: usize, (at, len): (i32, i32), n: i32| {
            let shown = len.min(n);
            match part {
                0 => (0, shown, at, shown),
                1 => (1, n - 2, at, len),
                _ => (n - shown, shown, at.saturating_add(len - shown), shown),
            }
        };
        slices
            .iter()
            .zip(self.ids.iter())
            .zip(PARTS)
            .filter_map(|(((buf, w, h), id), (i, j))| {
                let ((sx, sw, x, dw), (sy, sh, y, dh)) = (read(i, xs[i], *w), read(j, ys[j], *h));
                let src = Rectangle::new((f64::from(sx), f64::from(sy)).into(), (f64::from(sw), f64::from(sh)).into());
                (dw > 0 && dh > 0 && sw > 0 && sh > 0).then(|| (buf.clone(), id.clone(), src, Rectangle::new((x, y).into(), (dw, dh).into())))
            })
            .collect()
    }
}

/// Frames by window id, for the scene.
pub type Draws = HashMap<u64, Frame>;

/// The spinner when the painter has none: one still ring (no arc: nothing
/// turns without the painter), light gray, drawn in code into `dst`, `n`
/// pixels a side (premultiplied ARGB). The pointer's lies on a dark disc;
/// over a window there is none, the dim layer being under it.
fn still_ring(dst: &mut [u8], n: i32, pointer: bool) {
    let c = n as f32 / 2.0;
    let disc = c;
    // The pointer's proportions are its drawing's (design/cursors); the window's are the
    // library spinner's, a radius of 9 and a line of 1.9 in 24.
    let (track, width) = if pointer {
        (0.5875 * disc, (0.2375 * disc).max(1.0))
    } else {
        (n as f32 * 9.0 / 24.0, (n as f32 * 1.9 / 24.0).max(1.0))
    };
    // The pointer's ring is light gray on its disc; the window's is white on the dimmed window.
    let (back, ink) = if pointer { (0.8, 0xd0) } else { (0.0, 0xff) };
    for y in 0..n {
        for x in 0..n {
            let d = ((x as f32 + 0.5 - c).powi(2) + (y as f32 + 0.5 - c).powi(2)).sqrt();
            let a_disc = (disc - d + 0.5).clamp(0.0, 1.0);
            let a_ring = (width / 2.0 - (d - track).abs() + 0.5).clamp(0.0, 1.0);
            // The disc at 80%, the ring over it.
            let (v, a) = (ink as f32 * a_ring, (back * a_disc) * (1.0 - a_ring) + a_ring * a_disc);
            let v = (v * a_disc).round() as u8;
            let i = ((y * n + x) * 4) as usize;
            dst[i..i + 4].copy_from_slice(&[v, v, v, (a * 255.0).round() as u8]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        COVERED, MADE_RIM, NineSlice, Picture, Ring, SHADOW_FADE, SHADOW_INSIDE, SHADOW_REACH_MAX, SlicedPicture, SlicedPictures, Source, clear_under, corner_run, from_window, made_look,
        made_rim, made_shadow, nine_slices, place, rim_key, rim_width, shadow_key,
    };
    use crate::painter::{Appearance, RADIUS_MAX, SHADOW_SIDE_MAX};
    use smithay::{backend::renderer::element::Id, utils::Rectangle};
    use std::{
        rc::Rc,
        time::{Duration, Instant},
    };

    #[test]
    fn a_spinner_that_turns_back_goes_on_from_how_it_is() {
        let ms = Duration::from_millis;
        let ring = |is_going, from| Ring { is_going, since: Instant::now(), from };
        for (is_going, from, at) in [(false, 0.0, [0.0, 0.5, 1.0]), (true, 1.0, [1.0, 0.5, 0.0]), (false, 0.4, [0.4, 0.7, 1.0]), (true, 0.4, [0.4, 0.2, 0.0])] {
            let seen = [0, 90, 180].map(|t| ring(is_going, from).strength(ms(t)));
            assert!(seen.iter().zip(at).all(|(a, b)| (a - b).abs() < 1e-9), "{is_going} from {from}: {seen:?}");
            assert_eq!(ring(is_going, from).strength(ms(5000)), at[2], "and stays");
        }
        // With motion it is there from the first.
        assert_eq!(ring(false, 1.0).strength(ms(0)), 1.0);
    }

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

    /// Nothing of the shadow made in code is where the window covers the whole
    /// pixel, so that a see-through window does not show it, and nothing is
    /// missing where it covers part of one or none (T1021).
    #[test]
    fn made_shadow_is_clear_under_the_window() {
        for (r, b) in [(12, 16), (18, 16), (27, 24), (36, 32)] {
            let n = 2 * (b + 2 * r) + 1;
            let px = made_shadow(n, r, b, made_look(true, false), 1.0);
            let (half, mut clear) = (f64::from(n) / 2.0, 0);
            for y in 0..n {
                for x in 0..n {
                    let side = half - f64::from(b);
                    let d = crate::corners::sd_continuous(f64::from(x) + 0.5 - half, f64::from(y) + 0.5 - half, side, side, f64::from(r));
                    let i = ((y * n + x) * 4) as usize;
                    if d as f32 <= -0.5 {
                        assert_eq!(px[i..i + 4], [0; 4], "radius {r}: {x},{y}, {d} from the edge");
                        clear += 1;
                    } else if d < 1.0 {
                        assert!(f32::from(px[i + 3]) / 255.0 > made_look(true, false).0 * 0.8, "radius {r}: {x},{y}, {d} from the edge: {}", px[i + 3]);
                    }
                }
            }
            // The first row inside a straight edge is clear, the last outside it is not.
            let at = |y: i32| px[((y * n + n / 2) * 4 + 3) as usize];
            assert!(at(b) == 0 && at(b - 1) > 0 && clear > 0, "radius {r}: {} inside, {} outside", at(b), at(b - 1));
        }
    }

    /// The painter's shadow is cleared in the same pixels, also at a radius
    /// between two pixels, and every other is as it was painted.
    #[test]
    fn a_painted_shadow_is_cleared_under_the_window_only() {
        for (r, b) in [(12.0, 59), (16.5, 81), (18.0, 89), (54.0, 177)] {
            let n = 2 * (b + 2 * r as i32) + 1;
            let mut px = vec![200u8; (n * n * 4) as usize];
            clear_under(&mut px, n, r, b);
            let (from_edge, mut cleared) = (from_window(n, r, b), 0);
            for y in 0..n {
                for x in 0..n {
                    let (i, under) = (((y * n + x) * 4) as usize, from_edge(x, y) <= COVERED);
                    assert_eq!(px[i..i + 4], if under { [0; 4] } else { [200; 4] }, "radius {r}: {x},{y}, {} from the edge", from_edge(x, y));
                    cleared += i32::from(under);
                }
            }
            // All of the window but what its corners cut away.
            let side = n - 2 * b;
            assert!(cleared < side * side && cleared > side * side * 9 / 10, "radius {r}: {cleared} of {}", side * side);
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
            let whole = 2 * (f64::from(SHADOW_REACH_MAX + SHADOW_FADE + SHADOW_INSIDE) * scale).round() as u32 + 1;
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

    /// That picture of `n` pixels a side as a window draws it.
    fn sliced(px: &[u8], n: i32, a: i32, b: i32) -> NineSlice {
        let slices = nine_slices(px, n, a);
        let ids = slices.iter().map(|_| Id::new()).collect();
        NineSlice { picture: Rc::new(SlicedPicture { of: Source::Rim(0, 0, false), slices, a, b }), ids, around: Rectangle::default() }
    }

    /// A shadow's picture is made once while it is among the last ones used, and again after that; one that
    /// is anything else is another.
    #[test]
    fn a_shadow_is_made_once() {
        let made = |radius: u32| Source::Shadow(radius, 1.0f64.to_bits(), true, false);
        let (mut kept, mut count) = (SlicedPictures::default(), 0);
        let mut get = |of: &Source| {
            let was = count;
            let picture = kept.get(of, || {
                count += 1;
                Picture { px: vec![0; 3 * 3 * 4], n: 3, a: 1, b: 0 }
            });
            (picture, count - was)
        };
        let (first, n) = get(&made(0));
        assert_eq!(n, 1);
        let others = [
            Source::Shadow(0, 2.0f64.to_bits(), true, false),
            Source::Shadow(0, 1.0f64.to_bits(), false, false),
            Source::Shadow(0, 1.0f64.to_bits(), true, true),
            Source::Rim(0, 1.0f64.to_bits(), false),
        ];
        assert!(others.iter().all(|of| get(of).1 == 1));
        // As many as are kept, with it used in between.
        for radius in 1..=SlicedPictures::KEPT as u32 {
            assert_eq!(get(&made(radius)).1, 1);
            let (again, n) = get(&made(0));
            assert!(n == 0 && Rc::ptr_eq(&first, &again), "after {radius} others");
        }
        // The one used longest ago has gone, and is made again: another picture, the same shadow.
        assert_eq!((get(&made(2)).1, get(&made(1)).1), (0, 1));
    }

    /// The shadow's picture is drawn pixel for pixel around the window, its
    /// edges meeting it and one another, at any size of the window (T622).
    #[test]
    fn a_shadow_is_placed_by_the_pixel() {
        let (a, b, n) = (144, 104, 289);
        let shadow = sliced(&vec![9; (n * n * 4) as usize], n, a, b);
        for (w, h) in [(840, 455), (81, 80), (79, 300), (30, 31), (1, 1)] {
            let g = Rectangle::new((210, 53).into(), (w, h).into());
            let placed = shadow.place(g);
            let outer = Rectangle::new((210 - b, 53 - b).into(), (w + 2 * b, h + 2 * b).into());
            let mut covered = 0i64;
            for (i, (_, _, src, at)) in placed.iter().enumerate() {
                assert!(outer.contains_rect(*at), "{w}x{h}: {at:?} in {outer:?}");
                assert!(placed[..i].iter().all(|(_, _, _, other)| !other.overlaps(*at)), "{w}x{h}: {at:?} over another");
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

    /// An edge is never read at its ends, where filtering blends in what is
    /// outside the picture, however few pixels the picture has there (T795).
    #[test]
    fn an_edge_is_read_inside_its_ends() {
        for (n, a, long) in [(289, 144, 3), (290, 144, 3), (289, 143, 3), (289, 140, 9)] {
            let shadow = sliced(&vec![9; (n * n * 4) as usize], n, a, 104);
            let slices = &shadow.picture.slices;
            assert!(slices[..4].iter().all(|(_, w, h)| (*w, *h) == (a, a)));
            assert!(slices[4..6].iter().all(|(_, w, h)| (*w, *h) == (long, a)));
            assert!(slices[6..].iter().all(|(_, w, h)| (*w, *h) == (a, long)));
            let placed = shadow.place(Rectangle::from_size((840, 455).into()));
            assert_eq!(placed.len(), 8);
            let inside = f64::from(long) - 2.0;
            assert!(placed[4..6].iter().all(|(_, _, src, _)| (src.loc.x, src.size.w) == (1.0, inside)));
            assert!(placed[6..].iter().all(|(_, _, src, _)| (src.loc.y, src.size.h) == (1.0, inside)));
        }
    }

    /// The rim made in code is a line just inside the window's edge, its
    /// width in points, on every side of the picture and all round its
    /// corners, and its piece has room for them (T828).
    #[test]
    fn the_rim_is_a_line_inside_the_edge() {
        for (scale, lines) in [(1.0, 1), (1.25, 1), (1.5, 1), (2.0, 1), (3.0, 2), (4.0, 2)] {
            let key = rim_key(18, scale, Appearance::Light).unwrap();
            let (n, r) = (key.width() as i32, 18.0 * scale);
            let px = made_rim(n, r, rim_width(scale), MADE_RIM);
            let at = |x: i32, y: i32| f32::from(px[((y * n + x) * 4 + 3) as usize]) / f32::from(MADE_RIM[3]);
            for deep in 0..4 {
                let want = if deep < lines { 1.0 } else { 0.0 };
                for seen in [at(n / 2, deep), at(n / 2, n - 1 - deep), at(deep, n / 2), at(n - 1 - deep, n / 2)] {
                    assert!((seen - want).abs() < 0.01, "at {scale}, {deep} in: {seen} for {want}");
                }
            }
            // Nothing outside the corner, nothing deeper than the line.
            let from_edge = from_window(n, r, 0);
            for (x, y) in (0..n).flat_map(|y| (0..n).map(move |x| (x, y))) {
                let d = from_edge(x, y);
                let is_away = d >= 0.5 || d <= -(lines as f32 + 0.5);
                assert!(!is_away || at(x, y) == 0.0, "at {scale}, {x},{y}, {d} from the edge: {}", at(x, y));
            }
        }
        for r in 1..=RADIUS_MAX {
            for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 3.0] {
                let side = rim_key(r, scale, Appearance::Dark).unwrap().width();
                assert!(f64::from(side) >= 2.0 * 1.25 * f64::from(r) * scale, "radius {r} at {scale}: {side}");
            }
        }
    }

    /// Of an edge only the part with something in it is kept, and it stays at
    /// the window's side: a rim costs a strip as deep as its line.
    #[test]
    fn an_edge_is_as_deep_as_its_picture() {
        let (n, a) = (93, 46);
        let px = made_rim(n, 36.0, 1.0, MADE_RIM);
        let rim = sliced(&px, n, a, 0);
        assert!(rim.picture.slices[4..6].iter().all(|(_, w, h)| (*w, *h) == (3, 1)));
        assert!(rim.picture.slices[6..].iter().all(|(_, w, h)| (*w, *h) == (1, 3)));
        let placed: Vec<_> = rim.place(Rectangle::new((10, 20).into(), (840, 455).into())).into_iter().map(|(_, _, _, at)| at).collect();
        assert_eq!(placed[4], Rectangle::new((56, 20).into(), (748, 1).into()));
        assert_eq!(placed[5], Rectangle::new((56, 474).into(), (748, 1).into()));
        assert_eq!(placed[6], Rectangle::new((10, 66).into(), (1, 363).into()));
        assert_eq!(placed[7], Rectangle::new((849, 66).into(), (1, 363).into()));
        // A picture that is deeper on one side: each edge by its own.
        let mut px = vec![0u8; (n * n * 4) as usize];
        for y in 0..5 {
            px[(y * n * 4) as usize..((y + 1) * n * 4) as usize].fill(200);
        }
        let sizes: Vec<_> = nine_slices(&px, n, a)[4..].iter().map(|(_, w, h)| (*w, *h)).collect();
        assert_eq!(sizes, [(3, 5), (3, 1), (1, 3), (1, 3)]);
    }
}
