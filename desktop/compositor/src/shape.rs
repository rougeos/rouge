//! `rouge_window_shape_v1` (T120 stage 4, the compositor's half;
//! docs/window-frames.md, section 4; the protocol in
//! protocols/rouge-window-shape-v1.xml): a client states its window's
//! corner radius, the region where a press moves it, where the
//! compositor puts its own close, minimize and zoom buttons, and whether
//! it is drawn light or dark. All of its handling is here; decorations.rs
//! and frames.rs ask through `shape_radius`, `controls_rect`,
//! `in_drag_region` and `said_dark`.
//!
//! Every client may bind it: it describes only the client's own window.
//! - **Numbers the client chooses** are brought into ±`SANE` where they
//!   enter (a controls place, a region's rectangles: empty and negative
//!   ones dropped, the others clipped), and every sum made with them is
//!   done in 64 bits.
//! - **Pending until the commit.** A request only replaces pending state;
//!   at the toplevel's commit it becomes current once, if it changed
//!   (`recomputes` counts it). Nothing is clipped then: the window
//!   geometry is read when the shape is used (hit, drawn, reported), so a
//!   geometry that changes without a root commit (a subsurface's) is
//!   followed. Coordinates are relative to the window geometry's origin.
//! - **Never outside the window**: the drag region is intersected with the
//!   geometry at each use; the controls' block is clamped inside it, and
//!   there is none when the window is smaller than the block.
//! - **The toplevel's**: the state is cleared with the toplevel, and a
//!   request after it is gone is `gone`.
//! - Bounds: a radius above `RADIUS_MAX` is `bad_radius`; a region of more
//!   than `RECTS_MAX` rectangles is `too_complex` (Smithay at our pin gives
//!   a region's rectangles only as a copy, its count being private, so they
//!   are counted on the copy: the client paid a request for each rectangle,
//!   so the copy is linear in what it already made us store); a
//!   second shape object is `already_shaped`; an appearance that is neither
//!   light nor dark is `bad_appearance`. A window with the compositor's
//!   server-side frame ignores its shape, but for the appearance, which the
//!   frame follows.

use std::cell::RefCell;

use smithay::{
    desktop::Window,
    reexports::wayland_server::{
        Client, DataInit, DisplayHandle, New, Resource, WEnum, Weak,
        backend::{ClientId, GlobalId},
        protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Point, Rectangle},
    wayland::{
        Dispatch2, GlobalDispatch2,
        compositor::{RectangleKind, get_region_attributes, with_states},
        shell::xdg::ToplevelSurface,
    },
};

use crate::{painter::Appearance, state::Comp};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use smithay::reexports::wayland_protocols::xdg::shell::server::*;
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;
    pub mod __interfaces {
        use smithay::reexports::wayland_protocols::xdg::shell::server::__interfaces::*;
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-window-shape-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/rouge-window-shape-v1.xml");
}
use proto::{
    rouge_window_shape_manager_v1::{self as mgr, RougeWindowShapeManagerV1},
    rouge_window_shape_v1::{self as shape, RougeWindowShapeV1},
};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-window-shape-v1.xml");

/// The largest radius, in points (the painter's bound for a corner).
pub const RADIUS_MAX: u32 = crate::painter::RADIUS_MAX;
/// The most rectangles a drag region may be made of.
pub const RECTS_MAX: usize = 64;
/// The range a coordinate the client gives is brought into.
pub const SANE: i64 = 65536;
/// The controls' block: the three buttons' lights, in points (decorations.rs draws them).
const CONTROLS_W: i32 = crate::decorations::LIGHTS.0;
const CONTROLS_H: i32 = crate::decorations::LIGHTS.1;
/// The buttons as `set_disabled_controls` has them.
const CLOSE_BIT: u32 = shape::Control::Close as u32;
const MINIMIZE_BIT: u32 = shape::Control::Minimize as u32;

/// A rectangle of a region, normalized: inside ±SANE, not empty.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Rect {
    add: bool,
    x0: i64,
    y0: i64,
    x1: i64,
    y1: i64,
}

impl Rect {
    fn new(add: bool, r: Rectangle<i32, Logical>) -> Option<Rect> {
        let (x, y, w, h) = (r.loc.x as i64, r.loc.y as i64, r.size.w as i64, r.size.h as i64);
        if w <= 0 || h <= 0 {
            return None;
        }
        let c = |v: i64| v.clamp(-SANE, SANE);
        let rect = Rect { add, x0: c(x), y0: c(y), x1: c(x + w), y1: c(y + h) };
        (rect.x1 > rect.x0 && rect.y1 > rect.y0).then_some(rect)
    }

    /// Intersected with (0, 0)–(w, h).
    fn within(&self, w: i64, h: i64) -> Option<Rect> {
        let r = Rect { add: self.add, x0: self.x0.max(0), y0: self.y0.max(0), x1: self.x1.min(w), y1: self.y1.min(h) };
        (r.x1 > r.x0 && r.y1 > r.y0).then_some(r)
    }

    fn contains(&self, x: i64, y: i64) -> bool {
        x >= self.x0 && x < self.x1 && y >= self.y0 && y < self.y1
    }
}

/// What the client asked for, pending or current (normalized).
#[derive(Clone, Default, PartialEq, Eq)]
struct Asked {
    radius: u32,
    drag: Option<Vec<Rect>>,
    controls: Option<(i64, i64)>,
    /// None: it has not said.
    dark: Option<bool>,
    /// The buttons drawn disabled, bits of the protocol's `control`.
    disabled: u32,
    /// The window shows by itself that its app does not answer.
    is_marked: bool,
}

/// Kept on the toplevel's surface, cleared with the toplevel.
#[derive(Default)]
struct ShapeData {
    /// A shape object exists for it.
    object: bool,
    /// The newest shape object made for it, which the word of a quit goes to ([`says_quit`]).
    heard_by: Option<Weak<RougeWindowShapeV1>>,
    pending: Asked,
    dirty: bool,
    /// The object was destroyed: no shape at the next commit.
    dropped: bool,
    current: Option<Asked>,
    recomputes: u64,
}

fn with_data<T>(surface: &WlSurface, f: impl FnOnce(&mut ShapeData) -> T) -> T {
    with_states(surface, |s| {
        s.data_map.insert_if_missing(|| RefCell::new(ShapeData::default()));
        f(&mut s.data_map.get::<RefCell<ShapeData>>().unwrap().borrow_mut())
    })
}

/// Tells the window's client that the close sent next is for a quit or the session's end, not the
/// person's close of this window: `closes_for_quit`, where its shape object knows the event. Sent
/// just before that `xdg_toplevel.close` and with no other (paused.rs).
pub fn says_quit(toplevel: &ToplevelSurface) {
    let heard_by = with_data(toplevel.wl_surface(), |d| d.heard_by.clone());
    if let Some(object) = heard_by.and_then(|o| o.upgrade().ok()).filter(|o| o.version() >= shape::EVT_CLOSES_FOR_QUIT_SINCE) {
        object.closes_for_quit();
    }
}

/// The toplevel's role is gone: its shape with it (a new toplevel on the
/// same surface starts with none).
pub fn forget(surface: &WlSurface) {
    with_data(surface, |d| *d = ShapeData::default());
}

pub struct ShapeGlobal {
    _global: GlobalId,
}

impl ShapeGlobal {
    pub fn new(dh: &DisplayHandle) -> ShapeGlobal {
        ShapeGlobal { _global: dh.create_global::<Comp, RougeWindowShapeManagerV1, _>(5, ShapeManagerGlobal) }
    }
}

pub struct ShapeManagerGlobal;
pub struct ShapeManagerData;
/// A shape object's toplevel (none: made for a toplevel already gone).
pub struct ShapeObject(Option<ToplevelSurface>);

impl ShapeObject {
    /// Its toplevel's surface, while the toplevel lives.
    fn surface(&self) -> Option<&WlSurface> {
        self.0.as_ref().filter(|t| t.alive()).map(|t| t.wl_surface())
    }
}

impl GlobalDispatch2<RougeWindowShapeManagerV1, Comp> for ShapeManagerGlobal {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<RougeWindowShapeManagerV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, ShapeManagerData);
    }
}

/// One line for a protocol error, naming the client.
fn violation<R: Resource>(res: &R, code: u32, name: &str, msg: &str) {
    let who = res.client().map_or_else(|| "a client".to_string(), |c| format!("client {:?}", c.id()));
    tracing::warn!("shape: {who}: protocol error {name}: {msg}");
    res.post_error(code, msg.to_string());
}

impl Dispatch2<RougeWindowShapeManagerV1, Comp> for ShapeManagerData {
    fn request(
        &self,
        state: &mut Comp,
        _: &Client,
        res: &RougeWindowShapeManagerV1,
        req: mgr::Request,
        _: &DisplayHandle,
        init: &mut DataInit<'_, Comp>,
    ) {
        match req {
            mgr::Request::Destroy => {}
            mgr::Request::GetWindowShape { id, toplevel } => {
                let Some(tl) = state.xdg_shell_state.get_toplevel(&toplevel).filter(|t| t.alive()) else {
                    let obj = init.init(id, ShapeObject(None));
                    violation(&obj, shape::Error::Gone as u32, "gone", "the toplevel is gone");
                    return;
                };
                let surface = tl.wl_surface().clone();
                if with_data(&surface, |d| d.object) {
                    init.init(id, ShapeObject(None));
                    violation(res, mgr::Error::AlreadyShaped as u32, "already_shaped", "the toplevel already has a shape object");
                    return;
                }
                let object = init.init(id, ShapeObject(Some(tl)));
                with_data(&surface, |d| {
                    d.object = true;
                    d.heard_by = Some(object.downgrade());
                    d.dropped = false;
                    d.pending = Asked::default();
                    d.dirty = true;
                });
            }
        }
    }
}

impl Dispatch2<RougeWindowShapeV1, Comp> for ShapeObject {
    fn request(&self, _: &mut Comp, _: &Client, res: &RougeWindowShapeV1, req: shape::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        let Some(surface) = self.surface() else {
            if !matches!(req, shape::Request::Destroy) {
                violation(res, shape::Error::Gone as u32, "gone", "the toplevel is gone");
            }
            return;
        };
        match req {
            shape::Request::Destroy => with_data(surface, |d| {
                d.object = false;
                d.dropped = true;
                d.dirty = true;
            }),
            shape::Request::SetCornerRadius { radius } => {
                if radius > RADIUS_MAX {
                    violation(res, shape::Error::BadRadius as u32, "bad_radius", "a radius above 32 points");
                    return;
                }
                with_data(surface, |d| {
                    d.pending.radius = radius;
                    d.dirty = true;
                });
            }
            shape::Request::SetDragRegion { region } => {
                let rects = match region {
                    None => None,
                    Some(r) => {
                        let rects = get_region_attributes(&r).rects;
                        if rects.len() > RECTS_MAX {
                            violation(res, shape::Error::TooComplex as u32, "too_complex", "a drag region of more than 64 rectangles");
                            return;
                        }
                        Some(rects.into_iter().filter_map(|(k, r)| Rect::new(matches!(k, RectangleKind::Add), r)).collect())
                    }
                };
                with_data(surface, |d| {
                    d.pending.drag = rects;
                    d.dirty = true;
                });
            }
            shape::Request::SetControls { x, y } => with_data(surface, |d| {
                d.pending.controls = Some(((x as i64).clamp(-SANE, SANE), (y as i64).clamp(-SANE, SANE)));
                d.dirty = true;
            }),
            // The three below are of later versions: on an older object the library ends the client itself
            // (`invalid_method`), and they are not reached.
            shape::Request::SetDisabledControls { controls } => {
                if controls & !(CLOSE_BIT | MINIMIZE_BIT) != 0 {
                    violation(res, shape::Error::BadControl as u32, "bad_control", "a control that is neither close nor minimize");
                    return;
                }
                with_data(surface, |d| {
                    d.pending.disabled = controls;
                    d.dirty = true;
                });
            }
            shape::Request::SetAppearance { appearance } => {
                let dark = match appearance {
                    WEnum::Value(shape::Appearance::Light) => false,
                    WEnum::Value(shape::Appearance::Dark) => true,
                    _ => {
                        violation(res, shape::Error::BadAppearance as u32, "bad_appearance", "an appearance that is neither light nor dark");
                        return;
                    }
                };
                with_data(surface, |d| {
                    d.pending.dark = Some(dark);
                    d.dirty = true;
                });
            }
            shape::Request::SetOwnMark { mark } => {
                let is_marked = match mark {
                    WEnum::Value(shape::OwnMark::None) => false,
                    WEnum::Value(shape::OwnMark::NotAnswering) => true,
                    _ => {
                        violation(res, shape::Error::BadMark as u32, "bad_mark", "a mark that is neither none nor not_answering");
                        return;
                    }
                };
                with_data(surface, |d| {
                    d.pending.is_marked = is_marked;
                    d.dirty = true;
                });
            }
        }
    }

    fn destroyed(&self, _: &mut Comp, _: ClientId, _: &RougeWindowShapeV1) {
        // A client that goes without destroying it: the same as destroy.
        if let Some(s) = self.surface() {
            with_data(s, |d| {
                if d.object {
                    d.object = false;
                    d.dropped = true;
                    d.dirty = true;
                }
            });
        }
    }
}

/// The buttons the client asked to have drawn disabled, bits of the protocol's `control`: with a
/// server frame too. For the drawing alone: no press is refused here (the protocol says why).
fn disabled(tl: &ToplevelSurface) -> u32 {
    with_data(tl.wl_surface(), |d| d.current.as_ref().map_or(0, |s| s.disabled))
}

/// A rectangle with every number brought into ±SANE (sizes into 0 to
/// SANE), so that sums of a few of them fit in 32 bits.
pub fn sane_rect(r: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
    let s = SANE as i32;
    Rectangle::new((r.loc.x.clamp(-s, s), r.loc.y.clamp(-s, s)).into(), (r.size.w.clamp(0, s), r.size.h.clamp(0, s)).into())
}

/// A window's geometry as it is now, for sums: a client chooses it (and
/// the positions of its subsurfaces, which Smithay's bounding box follows),
/// so every place that adds or subtracts with it takes it from here. Its
/// size is the effective one (mode.rs: a window back from fullscreen or
/// maximized is the saved size until its client follows).
pub fn geometry(w: &Window) -> Rectangle<i32, Logical> {
    crate::mode::effective(w, own(w))
}

/// The geometry its client committed, in our points (an app drawn smaller
/// has points of its own: app_scale.rs).
pub fn own(w: &Window) -> Rectangle<i32, Logical> {
    crate::app_scale::rect(sane_rect(w.geometry()), crate::app_scale::of_window(w))
}

/// The box of a window's surfaces, in our points, from the same origin as
/// `own`'s.
pub fn bbox(w: &Window) -> Rectangle<i32, Logical> {
    crate::app_scale::rect_holding(sane_rect(w.bbox()), sane_rect(w.geometry()).loc, crate::app_scale::of_window(w))
}

/// A window's geometry size in points, as it is now.
fn size_of(w: &Window) -> (i64, i64) {
    let g = geometry(w);
    (g.size.w as i64, g.size.h as i64)
}

/// Whether the window's client says that it is drawn dark; None when it has said nothing (what is
/// drawn then: top_edge.rs, `appearance`). With the compositor's server frame too.
pub fn said_dark(w: &Window) -> Option<bool> {
    with_data(w.toplevel()?.wl_surface(), |d| d.current.as_ref()?.dark)
}

impl Comp {
    /// At a toplevel's commit: the pending shape becomes current, if it
    /// changed.
    pub fn shape_commit(&mut self, w: &Window) {
        let Some(tl) = w.toplevel() else { return };
        let changed = with_data(tl.wl_surface(), |d| {
            if !d.dirty {
                return false;
            }
            d.dirty = false;
            // Compared before anything is copied.
            if d.dropped {
                d.dropped = false;
                if d.current.is_none() {
                    return false;
                }
                d.current = None;
            } else if d.current.as_ref() == Some(&d.pending) {
                return false;
            } else {
                d.current = Some(d.pending.clone());
            }
            d.recomputes += 1;
            true
        });
        if changed {
            self.schedule_redraw();
        }
    }

    /// The current shape, unless the window has the compositor's server
    /// frame, given to `f` (no copy).
    fn with_shape<T>(&self, w: &Window, f: impl FnOnce(&Asked) -> T) -> Option<T> {
        let tl = w.toplevel()?;
        if crate::decorations::decorated(tl) {
            return None;
        }
        with_data(tl.wl_surface(), |d| d.current.as_ref().map(f))
    }

    /// Whether the window has a current shape (and no server frame).
    pub fn is_shaped(&self, w: &Window) -> bool {
        self.with_shape(w, |_| ()).is_some()
    }

    /// The radius to draw (points): Some (0 for square) when the window
    /// has a shape, bounded by half its smaller side, 0 while maximized or
    /// fullscreen; None without a shape.
    pub fn shape_radius(&self, w: &Window) -> Option<u32> {
        let r = self.with_shape(w, |s| s.radius)?;
        let mode = crate::mode::mode_of(w);
        let (max, full) = (mode == crate::mode::Mode::Maximized, matches!(mode, crate::mode::Mode::Fullscreen { .. }));
        let (gw, gh) = size_of(w);
        Some(if max || full { 0 } else { (r as i64).min(gw / 2).min(gh / 2).max(0) as u32 })
    }

    /// The controls' block (geometry-relative points, its top-left), clamped
    /// inside the window; none when the window is smaller than the block,
    /// fullscreen, or asked for none.
    pub fn controls_rect(&self, w: &Window) -> Option<Rectangle<i32, Logical>> {
        let (x, y) = self.with_shape(w, |s| s.controls)??;
        if matches!(crate::mode::mode_of(w), crate::mode::Mode::Fullscreen { .. }) {
            return None;
        }
        let (gw, gh) = size_of(w);
        let (bw, bh) = (CONTROLS_W as i64, CONTROLS_H as i64);
        if gw < bw || gh < bh {
            return None;
        }
        let x = x.clamp(0, gw - bw);
        let top = (y - bh / 2).clamp(0, gh - bh);
        Some(Rectangle::new((x as i32, top as i32).into(), (CONTROLS_W, CONTROLS_H).into()))
    }

    /// The buttons drawn disabled now, bits of the protocol's `control`: none while the client does
    /// not answer.
    fn disabled_now(&self, w: &Window) -> u32 {
        w.toplevel().filter(|_| self.answering(w)).map_or(0, disabled)
    }

    /// Whether the window's close button is drawn disabled.
    pub fn is_close_disabled(&self, w: &Window) -> bool {
        self.disabled_now(w) & CLOSE_BIT != 0
    }

    /// Whether the app said that the window may not be minimized.
    pub fn is_minimize_disabled(&self, w: &Window) -> bool {
        self.disabled_now(w) & MINIMIZE_BIT != 0
    }

    /// Whether the window shows by itself that its app does not answer: then nothing is drawn over it for
    /// that, and its close is still sent.
    pub fn shows_not_answering(&self, w: &Window) -> bool {
        w.toplevel().is_some_and(|tl| with_data(tl.wl_surface(), |d| d.current.as_ref().is_some_and(|s| s.is_marked)))
    }

    /// Whether a press at `pos` (global) is in a window's drag region:
    /// inside its window geometry as it is now, and its region; never while
    /// it is fullscreen.
    pub fn in_drag_region(&self, w: &Window, pos: Point<f64, Logical>) -> bool {
        if w.toplevel().is_none() || matches!(crate::mode::mode_of(w), crate::mode::Mode::Fullscreen { .. }) {
            return false;
        }
        let Some(loc) = self.space.element_location(w) else { return false };
        let (gw, gh) = size_of(w);
        let (x, y) = ((pos.x - loc.x as f64).floor() as i64, (pos.y - loc.y as f64).floor() as i64);
        if x < 0 || y < 0 || x >= gw || y >= gh {
            return false;
        }
        self.with_shape(w, |s| {
            s.drag.as_ref().is_some_and(|rects| rects.iter().fold(false, |inside, r| if r.contains(x, y) { r.add } else { inside }))
        })
        .unwrap_or(false)
    }

    /// For the `windows` report: the shape as current and as it applies
    /// now (the region as it is effective, the block where it is drawn,
    /// the radius drawn), and how many times one was made current.
    pub fn shape_report(&self, w: &Window) -> serde_json::Value {
        let Some(tl) = w.toplevel() else { return serde_json::Value::Null };
        let recomputes = with_data(tl.wl_surface(), |d| d.recomputes);
        let (gw, gh) = size_of(w);
        let controls = self.controls_rect(w).map(|r| [r.loc.x, r.loc.y + CONTROLS_H / 2]);
        // What the last frame drew (frames.rs): the radius its corners were
        // cut with, 0 where they stayed square.
        let drawn = w.user_data().get::<std::cell::RefCell<crate::state::WinData>>().map(|d| d.borrow().frame.drawn).unwrap_or(0);
        let radius_drawn = self.shape_radius(w).map(|_| drawn);
        let bits = self.disabled_now(w);
        let named = [(CLOSE_BIT, "close"), (MINIMIZE_BIT, "minimize")];
        let marked = self.shows_not_answering(w);
        let disabled: Vec<&str> = named.into_iter().filter(|(bit, _)| bits & bit != 0).map(|(_, name)| name).collect();
        self.with_shape(w, |s| {
            let drag = s.drag.as_ref().map(|rects| {
                rects
                    .iter()
                    .filter_map(|r| r.within(gw, gh))
                    .map(|r| serde_json::json!([if r.add { "add" } else { "sub" }, r.x0, r.y0, r.x1 - r.x0, r.y1 - r.y0]))
                    .collect::<Vec<_>>()
            });
            serde_json::json!({"radius": s.radius, "radius_drawn": radius_drawn, "drag": drag, "controls": controls, "dark": s.dark == Some(true), "disabled": disabled, "marked": marked, "recomputes": recomputes})
        })
        // Under our own bar only the appearance, the disabled buttons and the window's own mark apply.
        .unwrap_or_else(|| serde_json::json!({"dark": self.appearance(w) == Appearance::Dark, "disabled": disabled, "marked": marked, "recomputes": recomputes}))
    }
}
