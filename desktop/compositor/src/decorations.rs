//! Server frames (T120 stage 3; docs/window-frames.md): the title bar the
//! compositor draws above a window that asks for one through
//! xdg-decoration, made from the painter's pieces, and what a press on it
//! does.
//!
//! - **Geometry.** The client's surface is the window's content and the
//!   space places the content: the bar sits `BAR` points above it, outside
//!   the client's geometry. A new window is placed so that its bar is on
//!   the output; a maximized one fills the usable area with its bar, its
//!   content `BAR` points shorter; the size saved before it zooms is the
//!   content's.
//! - **The ground.** What the bar is behind its buttons is our own
//!   windows' material (T828): the renderer draws it (`Frame::ground`), as
//!   it draws theirs, in the window's own appearance, with the painter and
//!   without it.
//! - **The pieces.** Three buttons on the left in the classic order
//!   (close, minimize, zoom), and the title, each asked of the painter for
//!   the window's state (active or inactive, a button pressed). Until a
//!   button comes the fallback made in code is drawn (a gray disc), so a
//!   frame is never missing; a title has no fallback: without the
//!   painter's piece there is no title text. Each window keeps its own
//!   copy of what it draws (the damage tracker follows buffers).
//! - **Input.** The compositor alone answers a press on the frame, so a
//!   frame works when its app does not answer: a drag on the bar moves the
//!   window, the band around its rounded outline (and the bar's top
//!   points) resize it (grips.rs), a double press on the bar zooms it, a
//!   button shows its pressed piece while held and acts on a release
//!   inside it. Close asks the app to close (on an app marked not
//!   answering it is only logged: a click in the window asks, T2857). Minimize sends
//!   the window to the dock (minimize.rs); with none there it is drawn
//!   disabled (its inactive piece, on an active window too) and takes no
//!   press.

use std::{cell::RefCell, time::Duration};

use smithay::{
    backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer},
    desktop::{PopupManager, Window, WindowSurfaceType},
    reexports::{
        wayland_protocols::xdg::{decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode, shell::server::xdg_toplevel},
        wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Point, Rectangle, Size, Transform},
    wayland::{
        compositor::with_states,
        shell::xdg::{ToplevelSurface, XdgToplevelSurfaceData},
    },
};

use crate::{
    frames::{Frame, Ground},
    painter::{Appearance, BUTTON, Key, TITLE, fallback_px},
    state::{Comp, WinData, win_id},
};

/// A server frame's corner radius, in points: the design's window radius
/// (`rounded-window` in kit/design/tokens.md), the radius a shaped kit
/// window declares, so that both look the same (T450: it was 10).
/// The one place to change it; a painter's set may carry it later.
pub const FRAME_RADIUS: u32 = 18;
/// The measures of a bar and its buttons, in points: our own window frame's
/// (kit/packages/components/src/window-context.ts), the bar its short one.
/// One table, for the painter's pieces and for what is made in code without
/// it; `window-outline.test.mjs` in the kit holds it to the library's.
pub const BAR: i32 = 32;
/// A button's light: its side, and how far the next one's is from it. The
/// first is as far from the bar's start as from its top.
const LIGHT: i32 = 12;
const LIGHT_STEP: i32 = 20;
/// The three lights together, as a shaped window's client places them
/// (shape.rs).
pub const LIGHTS: (i32, i32) = (2 * LIGHT_STEP + LIGHT, LIGHT);
/// The side of a button's picture, its light in the middle: with room for
/// what is drawn around the light, up to a step.
const BUTTON_SIDE: i32 = 14;
/// The square around a light that takes its press. Not a step, as in the
/// library: the first one's would lie over the corner the window resizes
/// from (grips.rs), and a click there would close it.
const PRESS_SIDE: i32 = 14;
/// What a bar keeps free at its start and its end, and between its lights
/// and its title. The painter centers the title in the bar within the room
/// that is left, and gives the end side up first when it does not fit so
/// (titlePiece.tsx).
const BAR_PAD: i32 = (BAR - LIGHT) / 2;
const TITLE_GAP: i32 = 12;
const TITLE_INSET: i32 = BAR_PAD + LIGHTS.0 + TITLE_GAP;
const TITLE_END: i32 = BAR_PAD;
/// The most a title piece may be, in pixels (its kind's bound).
const TITLE_MAX_PX: f64 = 2048.0;
/// Two presses on a bar within this time are a double press, unless the pointer
/// went `DOUBLE_PRESS_MOVE` from the first (points, along both sides together).
/// So are two on an app in the launcher (opening.rs).
pub const DOUBLE_PRESS: Duration = Duration::from_millis(500);
pub const DOUBLE_PRESS_MOVE: f64 = 4.0;

/// The buttons, by their place from the left (and their number in the
/// protocol's button state).
pub const CLOSE: u32 = 0;
pub const MINIMIZE: u32 = 1;
pub const ZOOM: u32 = 2;
/// A button's looks (the protocol's).
const NORMAL: u32 = 0;
const PRESSED: u32 = 2;
const INACTIVE: u32 = 3;

/// What a point of a frame is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Bar,
    /// A fullscreen window's black backdrop (mode.rs): the window's, no
    /// client's.
    Backdrop,
    Button(u32),
    /// The edges to resize from (xdg_toplevel's resize_edge bits).
    Edges(u32),
    /// The content or a popup of a window whose app is not answering
    /// (D202): the compositor's, as a bar is.
    Stuck,
    /// The content or a popup of a window that a modal dialog holds
    /// (dialogs.rs).
    Held,
}

/// A window's outline, as the grips read it (`Comp::outline`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outline {
    pub rect: Rectangle<i32, Logical>,
    pub radius: f64,
    pub bar: Option<Rectangle<i32, Logical>>,
    pub resizable: bool,
}

/// What is under a point among the windows, front to back.
#[derive(PartialEq, Debug)]
pub enum WinHit {
    Surface(WlSurface, Point<f64, Logical>),
    Frame(Window, Part),
    Nothing,
}

/// What `Comp::lookup_check` found: the points asked, those with something of
/// a window, the windows passed over as not near (one for each point), and
/// where that changed the answer.
#[derive(Default)]
pub struct LookupCheck {
    pub points: usize,
    pub hits: usize,
    pub passed: usize,
    pub wrong: Vec<String>,
    /// The windows whose kept place is not the list's (placed.rs).
    pub misplaced: Vec<String>,
}

/// A press on a frame's button, held: the window, the button, and the
/// pointer button that pressed it.
#[derive(Clone, Copy)]
pub struct Held {
    window: u64,
    part: u32,
    pub button: u32,
    /// Its window showed by itself at the press that its app does not answer.
    was_marked: bool,
}

/// The last press on a bar, for the double press.
#[derive(Clone, Copy)]
pub struct LastBarPress {
    window: u64,
    at: std::time::Instant,
}

/// One piece of a bar: its slot, kind, state, the size asked (points),
/// where, its text.
type BarPiece = (usize, u32, u32, (i32, i32), Rectangle<i32, Logical>, String);

/// The slots of a bar's pieces.
const SLOTS: usize = 4;

/// A window's copies of its bar's pieces: for each slot, the key and the
/// piece's number (0: the fallback) it was copied from.
#[derive(Default)]
pub struct BarCopies {
    slots: [Option<(Key, u64, MemoryRenderBuffer)>; SLOTS],
}

/// Whether a toplevel has a server frame: the decoration mode as its
/// client acknowledged and committed it. Every decision on what is drawn
/// and hit reads this, never a mode only asked for: a client that is asked
/// to change and does not commit keeps what it had. (Maximized and
/// fullscreen are the window's mode, mode.rs, changed by the compositor.)
pub fn decorated(tl: &ToplevelSurface) -> bool {
    tl.with_committed_state(|s| s.is_some_and(|s| s.decoration_mode == Some(Mode::ServerSide)))
}

/// Whether a toplevel is asked to have a server frame (pending state): for
/// what the next configure carries (the size of a maximized window, which
/// leaves room for the bar), not for what is drawn.
pub fn frame_asked(tl: &ToplevelSurface) -> bool {
    tl.with_pending_state(|s| s.decoration_mode == Some(Mode::ServerSide))
}

fn is_maximized(w: &Window) -> bool {
    crate::mode::mode_of(w) == crate::mode::Mode::Maximized
}

fn is_fullscreen(w: &Window) -> bool {
    matches!(crate::mode::mode_of(w), crate::mode::Mode::Fullscreen { .. })
}

/// Whether a window draws a frame of its own: its client says so, through either protocol, or it
/// draws outside its geometry (a shadow, a border's margin). It has no frame of ours.
fn draws_own_frame(w: &Window) -> bool {
    w.toplevel().is_some_and(|tl| {
        !decorated(tl)
            && (w.user_data().get::<RefCell<WinData>>().is_some_and(|d| d.borrow().says_own_frame)
                || crate::shape::sane_rect(w.bbox()) != crate::shape::sane_rect(w.geometry()))
    })
}

/// The bar's rectangle above a content rectangle.
fn bar_rect(content: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
    Rectangle::new((content.loc.x, content.loc.y - BAR).into(), (content.size.w, BAR).into())
}

/// The square around a button's light, `side` wide.
fn around_light(light: Rectangle<i32, Logical>, side: i32) -> Rectangle<i32, Logical> {
    let more = (side - LIGHT) / 2;
    Rectangle::new((light.loc.x - more, light.loc.y - more).into(), (side, side).into())
}

fn inside(r: Rectangle<i32, Logical>, p: Point<f64, Logical>) -> bool {
    p.x >= r.loc.x as f64 && p.y >= r.loc.y as f64 && p.x < (r.loc.x + r.size.w) as f64 && p.y < (r.loc.y + r.size.h) as f64
}

/// What a surface asked for through KDE's protocol: server side or not.
struct KdeWish(std::cell::Cell<bool>);

/// Whether it asked through that protocol to draw its own.
pub fn kde_wants_own(surface: &WlSurface) -> bool {
    with_states(surface, |s| s.data_map.get::<KdeWish>().is_some_and(|w| !w.0.get()))
}

/// Whether a surface asked for a server frame through KDE's protocol.
pub fn kde_wants_server(surface: &WlSurface) -> bool {
    with_states(surface, |s| s.data_map.get::<KdeWish>().is_some_and(|w| w.0.get()))
}

/// KDE's older server-decoration protocol (`org_kde_kwin_server_decoration`),
/// which GTK 3 uses to ask for a server frame. Its default mode is server
/// (the protocol's way of saying a server frame is offered); a window that
/// asks for server side through it is treated exactly as one that asked
/// through xdg-decoration, and one that asks for client side, or releases
/// it, draws its own.
impl smithay::wayland::shell::kde::decoration::KdeDecorationHandler for Comp {
    fn kde_decoration_state(&self) -> &smithay::wayland::shell::kde::decoration::KdeDecorationState {
        &self.kde_decoration_state
    }

    fn request_mode(&mut self, surface: &WlSurface, decoration: &KdeDecoration, mode: smithay::reexports::wayland_server::WEnum<KdeMode>) {
        let smithay::reexports::wayland_server::WEnum::Value(mode) = mode else { return };
        // The answer is the mode asked: the protocol's acknowledgement.
        decoration.mode(mode);
        self.kde_set(surface, mode == KdeMode::Server);
    }

    fn release(&mut self, _decoration: &KdeDecoration, surface: &WlSurface) {
        self.kde_set(surface, false);
    }
}

/// After a commit that hid a window: the library has put its role back to its start, with the mode
/// that its client was given. The client's own word stands until it says another.
pub fn asked_still(w: &Window) {
    if w.user_data().get::<RefCell<WinData>>().is_some_and(|d| d.borrow().wants_frame)
        && let Some(tl) = w.toplevel()
    {
        tl.with_pending_state(|s| s.decoration_mode = Some(Mode::ServerSide));
    }
}

type KdeDecoration = smithay::reexports::wayland_protocols_misc::server_decoration::server::org_kde_kwin_server_decoration::OrgKdeKwinServerDecoration;
type KdeMode = smithay::reexports::wayland_protocols_misc::server_decoration::server::org_kde_kwin_server_decoration::Mode;

impl Comp {
    /// Its client says whether it wants a server frame, through either protocol: what it said last
    /// counts.
    pub fn frame_wanted(&self, surface: &WlSurface, is_wanted: bool) {
        if let Some(d) = self.window_for_surface(surface).as_ref().and_then(|w| w.user_data().get::<RefCell<WinData>>()) {
            let mut d = d.borrow_mut();
            (d.wants_frame, d.says_own_frame) = (is_wanted, !is_wanted);
        }
    }

    fn kde_set(&mut self, surface: &WlSurface, server: bool) {
        with_states(surface, |s| {
            s.data_map.insert_if_missing(|| KdeWish(std::cell::Cell::new(false)));
            s.data_map.get::<KdeWish>().unwrap().0.set(server);
        });
        let Some(tl) = self.window_for_surface(surface).and_then(|w| w.toplevel().cloned()) else { return };
        self.frame_wanted(surface, server);
        let mode = if server { Mode::ServerSide } else { Mode::ClientSide };
        if tl.with_pending_state(|s| s.decoration_mode) == Some(mode) {
            return;
        }
        tl.with_pending_state(|s| s.decoration_mode = Some(mode));
        if !self.decoration_changed(&tl) && tl.is_initial_configure_sent() {
            crate::mode::configure(&tl, true);
        }
    }

    /// A window's content rectangle (where the space places it).
    fn content_rect(&self, w: &Window) -> Option<Rectangle<i32, Logical>> {
        Some(Rectangle::new(self.space.element_location(w)?, crate::shape::geometry(w).size))
    }

    /// A server-framed window's whole frame: its bar and its content.
    pub fn frame_rect(&self, w: &Window) -> Option<Rectangle<i32, Logical>> {
        let tl = w.toplevel()?;
        // Fullscreen draws no frame (Astra 18).
        if !decorated(tl) || is_fullscreen(w) {
            return None;
        }
        let c = self.content_rect(w)?;
        Some(Rectangle::new((c.loc.x, c.loc.y - BAR).into(), (c.size.w, c.size.h + BAR).into()))
    }

    /// Where a maximized window's content goes: the usable area, less the
    /// bar if it has one.
    pub fn zoomed_rect(&self, tl: &ToplevelSurface) -> Rectangle<i32, Logical> {
        let screen = self.surface_screen(tl.wl_surface());
        let mut r = self.usable_rect(screen);
        if frame_asked(tl) {
            r.loc.y += BAR;
            r.size.h = (r.size.h - BAR).max(1);
        }
        r
    }

    /// The part of a window's frame at a point (outside its content).
    fn frame_part(&self, w: &Window, pos: Point<f64, Logical>) -> Option<Part> {
        // The buttons first: a server frame's, or a shaped window's controls.
        if let Some(i) = self.button_at(w, pos) {
            return Some(Part::Button(i));
        }
        let o = self.outline(w)?;
        crate::grips::grip(&self.grips, o.rect, o.radius, o.bar, o.resizable, pos)
    }

    /// What a window's grips are measured from (grips.rs): its visible
    /// outline, its bar, whether it resizes. None without a frame of ours
    /// (a window that draws its own and declared no shape) or fullscreen.
    pub fn outline(&self, w: &Window) -> Option<Outline> {
        let tl = w.toplevel()?;
        if is_fullscreen(w) {
            return None;
        }
        // A shaped window (shape.rs) asked us to be its frame: the resize
        // band outside its geometry; no bar.
        let content = self.content_rect(w)?;
        let deco = decorated(tl);
        let rect = if deco {
            self.frame_rect(w)?
        } else if self.is_shaped(w) {
            content
        } else {
            return None;
        };
        // The outline's radius: ours for a server frame, the shape's own
        // (0 when maximized) for a shaped window. grips.rs decides.
        let (bar, radius) = if deco { (Some(bar_rect(content)), FRAME_RADIUS) } else { (None, self.shape_radius(w).unwrap_or(0)) };
        Some(Outline { rect, radius: radius as f64, bar, resizable: !is_maximized(w) })
    }

    /// The radius of a window that draws its own frame and declared no shape (T2535): ours, as for
    /// a window we frame. Its corners are cut and our shadow goes around its geometry, in place of
    /// what it draws outside it. Not one maximized or fullscreen; one that neither says it draws a
    /// frame nor draws outside its geometry (a game, a picture viewer) stays as it draws.
    pub fn own_frame_radius(&self, w: &Window) -> Option<u32> {
        (crate::mode::mode_of(w) == crate::mode::Mode::Normal && !self.is_shaped(w) && draws_own_frame(w)).then_some(FRAME_RADIUS)
    }

    /// The button that a press at a point is for.
    fn button_at(&self, w: &Window, pos: Point<f64, Logical>) -> Option<u32> {
        (0u32..).zip(self.buttons(w)).find_map(|(i, r)| r.filter(|r| inside(*r, pos)).map(|_| i))
    }

    /// Where a window's three buttons take a press (global).
    pub fn buttons(&self, w: &Window) -> [Option<Rectangle<i32, Logical>>; 3] {
        self.lights(w).map(|light| light.map(|r| around_light(r, PRESS_SIDE)))
    }

    /// The lights of a window's three buttons, where they are (global): a
    /// server frame's in its bar (those that fit), or a shaped window's
    /// controls, clamped inside it; none when fullscreen.
    /// (Per pointer motion and per frame: allocates nothing.)
    fn lights(&self, w: &Window) -> [Option<Rectangle<i32, Logical>>; 3] {
        let none = [None; 3];
        let Some(tl) = w.toplevel() else { return none };
        if is_fullscreen(w) {
            return none;
        }
        let Some(content) = self.content_rect(w) else { return none };
        let light = |start: Point<i32, Logical>, i: i32| Rectangle::new((start.x + LIGHT_STEP * i, start.y).into(), (LIGHT, LIGHT).into());
        if decorated(tl) {
            let bar = bar_rect(content);
            let start = bar.loc + Point::from((BAR_PAD, BAR_PAD));
            return [0, 1, 2].map(|i| Some(light(start, i)).filter(|r| r.loc.x + r.size.w <= bar.loc.x + bar.size.w));
        }
        // TRIAL, never to land (T3178): our lights inside a GTK app's own header bar.
        if let Some((x, y, n)) = self.trial_lights(w) {
            return [0, 1, 2].map(|i| (i < n).then(|| light(content.loc + Point::from((x, y)), i)));
        }
        // The block is inside the window geometry (shape.rs clamps it, and
        // gives none for a window smaller than it), relative to its origin.
        let Some(block) = self.controls_rect(w) else { return none };
        [0, 1, 2].map(|i| Some(light(content.loc + block.loc, i)))
    }

    /// TRIAL, never to land (T3178): where `ROUGE_TRIAL_LIGHTS` puts our lights in a GTK window that
    /// draws its own frame, in points from its geometry: `title:x,y,n` entries joined by `;`, `*` for
    /// any title. An `n` of 0 is what a compositor can tell: one for a window with a parent, two for
    /// one of a fixed size, else three.
    fn trial_lights(&self, w: &Window) -> Option<(i32, i32, i32)> {
        static TABLE: std::sync::OnceLock<Vec<(String, [i32; 3])>> = std::sync::OnceLock::new();
        let table = TABLE.get_or_init(|| {
            let said = std::env::var("ROUGE_TRIAL_LIGHTS").unwrap_or_default();
            said.split(';')
                .filter_map(|e| {
                    let (title, rest) = e.rsplit_once(':')?;
                    let v: Vec<i32> = rest.split(',').filter_map(|v| v.parse().ok()).collect();
                    Some((title.to_owned(), <[i32; 3]>::try_from(v).ok()?))
                })
                .collect()
        });
        let tl = w.toplevel()?;
        // Nor a window that draws no frame of its own (`set_decorated(false)`): it has no bar either.
        if table.is_empty() || decorated(tl) || !(draws_own_frame(w) || is_maximized(w)) {
            return None;
        }
        let toolkit = crate::toolkit::learned(tl.wl_surface());
        if !matches!(toolkit, crate::toolkit::Toolkit::Gtk3 | crate::toolkit::Toolkit::Gtk4) {
            return None;
        }
        let title = Self::title_of(tl);
        let [x, y, mut n] = table.iter().find(|(t, _)| *t == title).or_else(|| {
            let any = if toolkit == crate::toolkit::Toolkit::Gtk3 { "*3" } else { "*" };
            table.iter().find(|(t, _)| t == any)
        }).map(|(_, v)| *v)?;
        if n == 0 {
            let (min, max) = with_states(tl.wl_surface(), |s| {
                let mut c = s.cached_state.get::<smithay::wayland::shell::xdg::SurfaceCachedState>();
                (c.current().min_size, c.current().max_size)
            });
            n = if tl.parent().is_some() { 1 } else if min.w > 0 && min == max { 2 } else { 3 };
        }
        Some((x, y, n))
    }

    /// What is under a point among the windows, front to back: a window's
    /// surfaces, or a frame (no client's).
    ///
    /// A window that a modal dialog holds (dialogs.rs) is hit as one whose app
    /// does not answer: its content and popups are no client's, and its frame
    /// comes before them. Its drag region stays the compositor's, as a bar is.
    ///
    /// No window is hit beside the desktop's area (edge.rs), nor while the
    /// screen's desktops move (row.rs), nor while the question about the paused
    /// apps is over them all (paused.rs).
    pub fn window_hit(&self, pos: Point<f64, Logical>) -> WinHit {
        if self.paused.question().is_some() || self.edge_strip().is_some_and(|s| s.contains(pos)) || self.screens[self.screen_at(pos)].row.is_moving() {
            return WinHit::Nothing;
        }
        self.window_hit_among(pos, |w, loc, g, pos| self.is_near(w, loc, g, pos))
    }

    /// The same, asking only the windows `is_asked` lets through (given its
    /// place, its geometry's origin and the point).
    fn window_hit_among(&self, pos: Point<f64, Logical>, is_asked: impl Fn(&Window, Point<i32, Logical>, Point<i32, Logical>, Point<f64, Logical>) -> bool) -> WinHit {
        for w in self.windows_in_sight().rev() {
            let Some(loc) = self.space.element_location(w) else { continue };
            // Where the client's surface is: the true geometry origin, in
            // f64 (the clamp in shape::geometry is for our own sums only).
            let g = w.geometry().loc;
            // The point as if it were drawn from its place alone (meet.rs).
            let rest = self.space.rest_points(w);
            let pos = pos - rest;
            if !is_asked(w, loc, g, pos) {
                continue;
            }
            // (A fullscreen window's smaller buffer is centered: mode.rs.)
            let off = self.mode_offset(w);
            // Its surfaces are looked through in its app's points
            // (app_scale.rs): a point of ours from there, over its factor.
            let k = crate::app_scale::of_window(w);
            let render_loc = Point::<f64, Logical>::from((loc.x as f64 - g.x as f64 * k + off.x as f64, loc.y as f64 - g.y as f64 * k + off.y as f64));
            let local = (pos - render_loc).downscale(k);
            // A window whose app is not answering: its content and popups
            // are no client's (D202), and its frame (bar, buttons, edges) is
            // hit before any of them (S6: a popup it left over the bar does
            // not take the close button's press).
            // One whose app is paused takes none either (paused.rs), as one that a dialog holds.
            let is_paused = || w.toplevel().is_some_and(|t| crate::paused::is_paused(t.wl_surface()));
            let kept = || if !self.answering(w) { Some(Part::Stuck) } else { (is_paused() || self.holder(w).is_some()).then_some(Part::Held) };
            let part = self.frame_part(w, pos);
            // A popup of the window is above everything of it.
            if let Some((s, p)) = w.surface_under(local, WindowSurfaceType::POPUP) {
                return match kept() {
                    Some(content) => WinHit::Frame(w.clone(), part.unwrap_or(content)),
                    None => WinHit::Surface(s, p.to_f64().upscale(k) + render_loc + rest),
                };
            }
            // The compositor's buttons are hit before the client's surface
            // at their place, whatever the client draws there.
            if let Some(i) = self.button_at(w, pos) {
                return WinHit::Frame(w.clone(), Part::Button(i));
            }
            // A grip is outside the outline the person sees, so before the
            // client's surface, which covers the corners' notches (grips.rs).
            if let Some(edges @ Part::Edges(_)) = part {
                return WinHit::Frame(w.clone(), edges);
            }
            // The client's surfaces, inside what its mode lets be seen of
            // them (mode.rs: a too-large buffer is cropped).
            let clip = self.mode_clip(w);
            if clip.is_none_or(|c| inside(c, pos))
                && let Some((s, p)) = w.surface_under(local, WindowSurfaceType::ALL)
            {
                return match kept() {
                    Some(Part::Held) if self.in_drag_region(w, pos) => WinHit::Frame(w.clone(), Part::Bar),
                    Some(content) => WinHit::Frame(w.clone(), part.unwrap_or(content)),
                    None => WinHit::Surface(s, p.to_f64().upscale(k) + render_loc + rest),
                };
            }
            if let Some(part) = part {
                return WinHit::Frame(w.clone(), part);
            }
            if self.mode_backdrop(w).is_some_and(|b| inside(b, pos)) {
                return WinHit::Frame(w.clone(), Part::Backdrop);
            }
        }
        WinHit::Nothing
    }

    /// Whether anything of a window may be at `pos`, by its boxes alone: a
    /// motion asks nothing more of the windows far from the pointer (T1039;
    /// docs/proposals/pointer-lookup.md). It may say yes of a point where the
    /// window has nothing, never no of one where it has something: what a
    /// window gets hit by is inside one of these.
    fn is_near(&self, w: &Window, loc: Point<i32, Logical>, geometry: Point<i32, Logical>, pos: Point<f64, Logical>) -> bool {
        // Its backdrop and its place on the output are its mode's.
        if crate::mode::mode_of(w) != crate::mode::Mode::Normal {
            return true;
        }
        // In f64: a client chooses these, and their sums may pass an i32.
        let has = |x: i64, y: i64, size: Size<i32, Logical>, around: f64| {
            let (x, y) = (pos.x - (loc.x as i64 + x) as f64, pos.y - (loc.y as i64 + y) as f64);
            x >= -around && y >= -around && x <= size.w as f64 + around && y <= size.h as f64 + around
        };
        // Its surfaces, where they are drawn.
        let scaled = crate::app_scale::of_window(w) != 1.0;
        // (An app's drawn smaller, in our points: app_scale.rs.)
        let (surfaces, geometry) = if scaled { (crate::shape::bbox(w), crate::shape::own(w).loc) } else { (w.bbox(), geometry) };
        let from = |surface: i32, geometry: i32| surface as i64 - geometry as i64;
        if has(from(surfaces.loc.x, geometry.x), from(surfaces.loc.y, geometry.y), surfaces.size, 0.0) {
            return true;
        }
        // Its frame, with room for a bar whether it has one or not, and the
        // grips around it (its buttons are inside).
        let content = crate::shape::geometry(w).size;
        if has(0, -(BAR as i64), (content.w, content.h.saturating_add(BAR)).into(), self.grips.out) {
            return true;
        }
        // Its popups may be anywhere.
        w.toplevel().is_some_and(|t| PopupManager::popups_for_surface(t.wl_surface()).next().is_some())
    }

    /// For the check (`test_lookup`): what is under each point of a grid over
    /// the output, `step` points apart, found as a motion finds it and with
    /// every window asked.
    pub fn lookup_check(&self, step: usize) -> LookupCheck {
        let mut check = LookupCheck { misplaced: self.space.misplaced(self.unmapped.iter()), ..Default::default() };
        let passed = std::cell::Cell::new(0);
        let size = self.output_rect(self.main_screen()).size;
        for y in (0..size.h).step_by(step) {
            for x in (0..size.w).step_by(step) {
                let pos = Point::from((x as f64 + 0.5, y as f64 + 0.5));
                let found = self.window_hit_among(pos, |w, loc, g, pos| {
                    let near = self.is_near(w, loc, g, pos);
                    passed.set(passed.get() + usize::from(!near));
                    near
                });
                let all = self.window_hit_among(pos, |_, _, _, _| true);
                check.points += 1;
                check.hits += usize::from(all != WinHit::Nothing);
                if found != all {
                    check.wrong.push(format!("at {x}, {y}: {found:?}, and {all:?} with every window asked"));
                }
            }
        }
        check.passed = passed.get();
        check
    }

    /// A press on a frame: the compositor's alone, the client sees none.
    pub fn frame_press(&mut self, w: &Window, part: Part, button: u32, time: smithay::backend::input::InputTime) {
        self.press_on(w);
        match part {
            // The dialog that holds it has come forward.
            Part::Held => {}
            // The modifier drag works from the backdrop as from anywhere on
            // the window: it takes it out.
            Part::Backdrop => {
                if self.seat.get_keyboard().is_some_and(|k| crate::pointer::window_modifiers(&k.modifier_state())) {
                    self.window_grab(w, button, time, 0);
                }
            }
            Part::Edges(edges) => self.window_grab(w, button, time, edges),
            // A held window's own bar (`window_hit`) moves it by the first button
            // alone, as while it is not held (pointer.rs, `button_input`).
            Part::Bar if button != 0x110 && !w.toplevel().is_some_and(decorated) => {}
            // A window whose app is not answering moves from anywhere in
            // it, by the bar's rule when maximized (taken out at the first
            // motion); fullscreen, nothing (D202).
            // And a click in it, a press let go where it was made, asks the person whether to wait for it
            // or to force it to quit (T2857): the move says so. Fullscreen there is no move: at the press.
            Part::Stuck => {
                if matches!(crate::mode::mode_of(w), crate::mode::Mode::Fullscreen { .. }) {
                    if button == 0x110 {
                        self.stuck_clicked(w);
                    }
                } else {
                    self.window_grab(w, button, time, 0);
                    self.stuck_pressed = (button == 0x110).then(|| w.clone());
                }
            }
            Part::Bar => {
                let now = std::time::Instant::now();
                let id = win_id(w);
                if self.bar_last.is_some_and(|l| l.window == id && now.duration_since(l.at) < DOUBLE_PRESS) {
                    self.bar_last = None;
                    self.mode_zoom(w);
                } else {
                    self.bar_last = Some(LastBarPress { window: id, at: now });
                    self.window_grab(w, button, time, 0);
                }
            }
            // Switched off, as with no dock to go to (minimize.rs): its press does nothing.
            Part::Button(MINIMIZE) if !self.can_minimize(w) => {}
            // The dialog that holds the window has come forward. Its app could
            // not ask about unsaved work under that dialog, and the dialog would
            // lose its window. The person can close the dialog. Nor does the
            // release close it, if the hold ends before.
            Part::Button(CLOSE) if self.holder(w).is_some() => {
                tracing::info!("close: window {} is held by a dialog: not closed", win_id(w));
            }
            Part::Button(i) => {
                self.bar_held = Some(Held { window: win_id(w), part: i, button, was_marked: self.shows_not_answering(w) });
                self.schedule_redraw();
            }
        }
    }

    /// The person asks for `w` to close: by the red button, or by Alt-F4 (keys.rs).
    pub fn close_asked(&mut self, w: &Window) {
        self.ping_window(w);
        self.closed_by_person(w);
        self.send_close(w);
    }

    /// A release while a frame's button is held: it acts if the pointer is
    /// still on it. True when the release was the held button's.
    pub fn frame_release(&mut self, button: u32, pos: Point<f64, Logical>) -> bool {
        let Some(held) = self.bar_held.filter(|h| h.button == button) else { return false };
        self.bar_held = None;
        self.schedule_redraw();
        let Some(w) = self.windows_in_sight().find(|w| win_id(w) == held.window).cloned() else { return true };
        if self.frame_part(&w, pos - self.space.rest_points(&w)) != Some(Part::Button(held.part)) {
            return true;
        }
        match held.part {
            // What draws a window that shows it by itself can still close it (T662), also if it takes the
            // word back while the button is held.
            CLOSE if !self.answering(&w) && !self.shows_not_answering(&w) && !held.was_marked => {
                tracing::info!("close: window {} is not answering: not closed", held.window);
            }
            // Held since the press.
            CLOSE if self.holder(&w).is_some() => {
                tracing::info!("close: window {} is held by a dialog by now: not closed", held.window);
            }
            CLOSE => self.close_asked(&w),
            MINIMIZE => self.minimize(&w),
            ZOOM => self.mode_zoom(&w),
            _ => {}
        }
        true
    }

    /// After a window's decoration mode changed: a maximized one fills
    /// the usable area again, and a bar is kept on the output.
    /// True if a configure went to `tl` for it.
    pub fn decoration_changed(&mut self, tl: &ToplevelSurface) -> bool {
        let screen = self.surface_screen(tl.wl_surface());
        let Some(w) = self.window_for_surface(tl.wl_surface()) else { return false };
        // A window in another mode is the mode's to fit (mode.rs), shown or
        // not yet (Astra 10): a maximized one's area loses or gains the
        // bar; a fullscreen one has none.
        let mut sent = false;
        if crate::mode::mode_of(&w) != crate::mode::Mode::Normal {
            sent = self.mode_refit().iter().any(|t| t == tl);
        } else if let Some(loc) = self.space.element_location(&w) {
            if crate::state::untouched(&w) {
                // Nobody moved it: placed again with its bar as it is now,
                // where a fresh start would put it (T292, scale.rs).
                let at = self.place_again(&w);
                if at != loc {
                    self.space.relocate_element(&w, at);
                    self.dialogs_again(&w);
                }
            } else if frame_asked(tl) && loc.y < self.usable_rect(screen).loc.y + BAR {
                let y = self.usable_rect(screen).loc.y + BAR;
                self.space.relocate_element(&w, Point::<i32, Logical>::from((loc.x, y)));
            }
        }
        self.schedule_redraw();
        sent
    }

    /// The title of a window, for its title piece.
    fn title_of(tl: &ToplevelSurface) -> String {
        with_states(tl.wl_surface(), |s| {
            s.data_map.get::<XdgToplevelSurfaceData>().and_then(|d| d.lock().unwrap().title.clone()).unwrap_or_default()
        })
    }

    /// A server-framed window's bar for the next picture (before each
    /// frame): asks the painter for what it shows.
    pub fn bar_prepare(&mut self, w: &Window, data: &RefCell<WinData>, frame: &mut Frame) {
        let Some(tl) = w.toplevel() else { return };
        let deco = decorated(tl) && !is_fullscreen(w);
        let lights = self.lights(w);
        let Some(content) = self.content_rect(w).filter(|_| deco || lights.iter().any(Option::is_some)) else {
            data.borrow_mut().frame.bar = BarCopies::default();
            return;
        };
        let scale = self.draw_scale(self.window_screen(w));
        let s120 = (scale * 120.0).round() as u32;
        // A piece is asked at its size in points times the scale, rounded
        // up, and read one for one: its place covers the pixels the
        // window's one rule gives it (frames.rs, `snap`: each edge from the
        // window's surface origin, as the renderer places it, rounded half
        // up: frames.rs, `edge`), which is that size or a pixel less, never
        // more, even across the origin, and the pixel less is left out of its
        // source (the side away from the frame's line), never squeezed
        // into it (T292; from the surface origin, not the output's, since
        // T352: the same pixels wherever the window sits).
        let px = |v: i32| (v as f64 * scale).ceil().max(1.0) as u32;
        let origin = piece_origin(content.loc, crate::shape::geometry(w).loc, self.mode_offset(w));
        let active = tl.with_pending_state(|s| s.states.contains(xdg_toplevel::State::Activated));
        let bar = bar_rect(content);
        let id = win_id(w);
        let pointer = self.seat.get_pointer().map(|p| p.current_location() - self.space.rest_points(w));

        // In the window's own appearance (T812), read from its picture where its app does not say it (T1534).
        self.top_shown(w);
        let appearance = self.appearance(w);
        let mut pieces: Vec<BarPiece> = Vec::new();
        let state = u32::from(!active);
        // (Its outline is the frame's: frames.rs, `shadow_and_corners`.)
        frame.ground = (deco && bar.size.w > 0).then_some(Ground { bar, outline: None, is_dark: appearance == Appearance::Dark });
        for (i, light) in (0u32..).zip(lights).filter_map(|(i, r)| Some((i, r?))) {
            let held = self.bar_held.is_some_and(|h| h.window == id && h.part == i) && pointer.is_some_and(|p| inside(around_light(light, PRESS_SIDE), p));
            // Minimize that cannot be now (minimize.rs) is drawn disabled, as an
            // inactive window's is, and it takes no press. Close is drawn
            // so when the client asked (T858); its press goes on as ever.
            let look = if (i == MINIMIZE && !self.can_minimize(w)) || (i == CLOSE && self.is_close_disabled(w)) {
                INACTIVE
            } else if held {
                PRESSED
            } else if active {
                NORMAL
            } else {
                INACTIVE
            };
            pieces.push((i as usize, BUTTON, i * 4 + look, (BUTTON_SIDE, BUTTON_SIDE), around_light(light, BUTTON_SIDE), String::new()));
        }
        let title = if deco { Self::title_of(tl) } else { String::new() };
        let tw = ((bar.size.w - TITLE_INSET - TITLE_END) as f64).min(TITLE_MAX_PX / scale).floor() as i32;
        if !title.is_empty() && tw >= 1 {
            // (A bar too wide for the piece keeps the title centered all the same.)
            let x = (bar.size.w - tw + TITLE_INSET - TITLE_END) / 2;
            let r = Rectangle::new((bar.loc.x + x, bar.loc.y).into(), (tw, BAR).into());
            pieces.push((3, TITLE, state, (tw, BAR), r, title));
        }

        let mut d = data.borrow_mut();
        let copies = &mut d.frame.bar.slots;
        let mut used = [false; SLOTS];
        for (slot, kind, st, (w_pt, h_pt), at, text) in pieces {
            if at.size.w <= 0 {
                continue;
            }
            let (pw, ph) = (px(w_pt), px(h_pt));
            let Some(key) = Key::new(kind, st, pw, ph, s120, appearance, &text) else { continue };
            self.painter.want(&key);
            let number = self.painter.current(&key).map_or(0, |p| p.number);
            let fresh = copies[slot].as_ref().is_none_or(|(k, n, _)| *k != key || *n != number);
            if fresh {
                let bytes = match self.painter.current(&key) {
                    Some(p) => p.px().map(<[u8]>::to_vec),
                    None => fallback_px(&key),
                };
                copies[slot] = bytes.map(|b| {
                    let buf = MemoryRenderBuffer::from_slice(&b, Fourcc::Argb8888, (pw as i32, ph as i32), 1, Transform::Normal, None);
                    (key, number, buf)
                });
            }
            if let Some((_, _, buf)) = &copies[slot] {
                used[slot] = true;
                let (dw, dh) = piece_size(at, origin, scale, pw, ph);
                frame.bar.push((buf.clone(), Rectangle::new((0.0, ph as f64 - dh).into(), (dw, dh).into()), at));
            }
        }
        for (slot, u) in copies.iter_mut().zip(used) {
            if !u {
                *slot = None;
            }
        }
        // Drawn front first: the title over the buttons.
        frame.bar.reverse();
    }
}

/// How many of a piece's `max` pixels are read for its place: the pixels
/// from its first edge rounded to its last edge rounded (`a`: its first
/// edge from the window's surface origin, `n`: its length, in points; as
/// frames.rs `snap` places it), within 1 and `max`
/// (1 when `max` is 0). Summed in i64 (A1 of the outside review: the
/// numbers are the compositor's, bounded well inside an i32 by
/// `shape::sane_rect` and its placing, and `max` is never 0 as `Key::new`
/// refuses that; this holds without either).
fn piece_span(a: i64, n: i32, scale: f64, max: u32) -> f64 {
    let span = (crate::frames::edge(a.saturating_add(n as i64), scale) as i64).saturating_sub(crate::frames::edge(a, scale) as i64);
    span.clamp(1, (max as i64).max(1)) as f64
}

/// The window's surface origin, from its content's place, its geometry's
/// offset and its mode's (`bar_prepare`).
/// Summed saturating (A of the second outside reading of T352).
fn piece_origin(content: Point<i32, Logical>, geometry: Point<i32, Logical>, mode: Point<i32, Logical>) -> Point<i32, Logical> {
    let f = |c: i32, g: i32, m: i32| c.saturating_sub(g).saturating_add(m);
    (f(content.x, geometry.x, mode.x), f(content.y, geometry.y, mode.y)).into()
}

/// How many of a piece's pixels are read, across and down, for its place
/// `at` (`piece_span`), from the window's surface origin.
fn piece_size(at: Rectangle<i32, Logical>, origin: Point<i32, Logical>, scale: f64, pw: u32, ph: u32) -> (f64, f64) {
    let d = |a: i32, o: i32| a as i64 - o as i64;
    (piece_span(d(at.loc.x, origin.x), at.size.w, scale, pw), piece_span(d(at.loc.y, origin.y), at.size.h, scale, ph))
}

#[cfg(test)]
mod tests {
    use super::{BAR, piece_origin, piece_size, piece_span};

    /// 7 of the outside reading of T352: a piece that crosses its window's
    /// surface origin (a geometry offset puts the bar across it) is placed
    /// on no more pixels than it was asked for, and read for as many.
    #[test]
    fn piece_across_the_origin() {
        use smithay::utils::Rectangle;
        for scale in [1.25, 1.5, 5.0 / 3.0, 1.75, 2.0, 3.0] {
            for a in -40..=40 {
                for n in [1, 12, 28, 177] {
                    let placed = crate::frames::snap((0, 0).into(), Rectangle::new((a, a).into(), (n, n).into()), scale);
                    let max = (n as f64 * scale).ceil() as u32;
                    assert!(placed.size.w as u32 <= max && placed.size.h as u32 <= max, "{scale}: {a} {n}: placed {placed:?}, asked {max}");
                    assert_eq!(piece_span(a as i64, n, scale, max), placed.size.h as f64, "{scale}: {a} {n}");
                }
            }
        }
    }

    /// A of the second outside reading of T352: the origin and a piece's
    /// size at the numbers' ends neither overflow nor panic.
    #[test]
    fn piece_origin_and_size_at_the_ends() {
        use smithay::utils::Rectangle;
        let o = piece_origin((i32::MAX, i32::MIN).into(), (i32::MIN, i32::MAX).into(), (i32::MAX, i32::MIN).into());
        let at = Rectangle::new((i32::MAX - 5, i32::MIN).into(), (10, 10).into());
        let (dw, dh) = piece_size(at, o, 1.5, 3, 3);
        assert!((1.0..=3.0).contains(&dw) && (1.0..=3.0).contains(&dh));
        let (dw, dh) = piece_size(at, (i32::MIN, i32::MAX).into(), 1.5, 3, 3);
        assert!((1.0..=3.0).contains(&dw) && (1.0..=3.0).contains(&dh));
    }

    /// C2 (b) of the outside reading (T352): a piece is read for exactly the
    /// pixels it is placed on, and the same ones wherever its window sits.
    #[test]
    fn piece_read_as_placed() {
        use smithay::utils::Rectangle;
        for scale in [1.0, 1.25, 1.5, 5.0 / 3.0, 1.75, 2.0, 3.0] {
            for x in 0..8 {
                for (off, n) in [(0, 12), (12, 177), (189, 12), (63, 75), (3, 1)] {
                    let anchor = (x, 5).into();
                    let at = Rectangle::new((x + off, 5 - BAR).into(), (n, BAR).into());
                    let placed = crate::frames::snap(anchor, at, scale);
                    let max = (n as f64 * scale).ceil() as u32;
                    assert_eq!(piece_span(off as i64, n, scale, max), placed.size.w as f64, "{scale} at {x}: {off} {n}");
                    assert_eq!(piece_span(-BAR as i64, BAR, scale, 999), placed.size.h as f64);
                    assert_eq!(placed, crate::frames::snap((0, 5).into(), Rectangle::new((off, 5 - BAR).into(), (n, BAR).into()), scale));
                }
            }
        }
    }

    /// A1 of the outside reading: no overflow and no panic for any edge
    /// or length, nor for a piece of no pixels.
    #[test]
    fn piece_span_bounded() {
        assert_eq!(piece_span(i32::MAX as i64 - 5, 10, 1.0, 3), 3.0);
        assert_eq!(piece_span(i32::MIN as i64, -10, 2.0, 3), 1.0);
        assert_eq!(piece_span(0, 5, 1.0, 0), 1.0);
        assert_eq!(piece_span(10, 7, 1.5, 100), 11.0);
    }
}
