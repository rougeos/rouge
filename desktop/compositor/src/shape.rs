//! `rouge_window_shape_v1` (T120 stage 4, the compositor's half;
//! docs/window-frames.md, section 4; the protocol in
//! protocols/rouge-window-shape-v1.xml): a client states its window's
//! corner radius, the region where a press moves it, and where the
//! compositor puts its own close, minimize and zoom buttons. All of its
//! handling is here; what the shape changes is read through `shape_of`
//! (frames.rs: the radius; decorations.rs: the buttons, the resize band and
//! the drag region).
//!
//! Every client may bind it: it describes only the client's own window. A
//! request only replaces pending state; at the surface's commit the pending
//! state becomes current once (`recomputes` counts it), the drag region is
//! clipped to the window geometry and the controls' block clamped inside
//! it (again when the geometry changes). Bounds: a radius above
//! `RADIUS_MAX` is `bad_radius`; a drag region of more than `RECTS_MAX`
//! rectangles is `too_complex`; a second shape object for a toplevel is
//! `already_shaped`; a request after the toplevel is gone is `gone`. A
//! window with the compositor's server-side frame ignores its shape.

use std::cell::RefCell;

use smithay::{
    desktop::Window,
    reexports::wayland_server::{
        Client, DataInit, DisplayHandle, New, Resource,
        backend::{ClientId, GlobalId},
        protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Point, Rectangle},
    wayland::{
        Dispatch2, GlobalDispatch2,
        compositor::{RectangleKind, RegionAttributes, get_region_attributes, with_states},
    },
};

use crate::state::Comp;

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
/// The controls' block: three buttons, in points (decorations.rs draws them).
pub const CONTROLS_W: i32 = 54;
pub const CONTROLS_H: i32 = 14;

/// What the client asked for, pending or current.
#[derive(Clone, Default)]
struct Asked {
    radius: u32,
    drag: Option<Vec<(RectangleKind, Rectangle<i32, Logical>)>>,
    controls: Option<(i32, i32)>,
}

/// A window's shape, as the compositor uses it (surface-local points).
#[derive(Clone, Default)]
pub struct Shape {
    pub radius: u32,
    /// Clipped to the window geometry.
    pub drag: Option<RegionAttributes>,
    /// The controls' block's top-left, clamped inside the window geometry.
    pub controls: Option<Point<i32, Logical>>,
}

/// Kept on the toplevel's surface.
#[derive(Default)]
struct ShapeData {
    /// A shape object exists for it.
    object: bool,
    pending: Asked,
    dirty: bool,
    /// The object was destroyed: no shape at the next commit.
    dropped: bool,
    asked: Option<Asked>,
    current: Option<Shape>,
    /// The window geometry `current` was clipped to.
    clipped_to: Rectangle<i32, Logical>,
    recomputes: u64,
}

fn with_data<T>(surface: &WlSurface, f: impl FnOnce(&mut ShapeData) -> T) -> T {
    with_states(surface, |s| {
        s.data_map.insert_if_missing(|| RefCell::new(ShapeData::default()));
        f(&mut s.data_map.get::<RefCell<ShapeData>>().unwrap().borrow_mut())
    })
}

pub struct ShapeGlobal {
    _global: GlobalId,
}

impl ShapeGlobal {
    pub fn new(dh: &DisplayHandle) -> ShapeGlobal {
        ShapeGlobal { _global: dh.create_global::<Comp, RougeWindowShapeManagerV1, _>(1, ShapeManagerGlobal) }
    }
}

pub struct ShapeManagerGlobal;
pub struct ShapeManagerData;
/// A shape object's toplevel surface (none: made after its toplevel went).
pub struct ShapeObject(Option<WlSurface>);

impl GlobalDispatch2<RougeWindowShapeManagerV1, Comp> for ShapeManagerGlobal {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<RougeWindowShapeManagerV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, ShapeManagerData);
    }

    fn can_view(&self, _: &Client) -> bool {
        true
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
                let Some(tl) = state.xdg_shell_state.get_toplevel(&toplevel) else {
                    // The toplevel is already gone.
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
                with_data(&surface, |d| {
                    d.object = true;
                    d.dropped = false;
                    d.pending = Asked::default();
                    d.dirty = true;
                });
                init.init(id, ShapeObject(Some(surface)));
            }
        }
    }
}

impl Dispatch2<RougeWindowShapeV1, Comp> for ShapeObject {
    fn request(&self, _: &mut Comp, _: &Client, res: &RougeWindowShapeV1, req: shape::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        let Some(surface) = self.0.as_ref().filter(|s| s.is_alive()) else {
            if !matches!(req, shape::Request::Destroy) {
                violation(res, shape::Error::Gone as u32, "gone", "the toplevel is gone");
            }
            return;
        };
        if matches!(req, shape::Request::Destroy) {
            {
                with_data(surface, |d| {
                    d.object = false;
                    d.dropped = true;
                    d.dirty = true;
                });
            }
            return;
        }
        match req {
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
                let rects = region.map(|r| get_region_attributes(&r).rects);
                if rects.as_ref().is_some_and(|r| r.len() > RECTS_MAX) {
                    violation(res, shape::Error::TooComplex as u32, "too_complex", "a drag region of more than 64 rectangles");
                    return;
                }
                with_data(surface, |d| {
                    d.pending.drag = rects;
                    d.dirty = true;
                });
            }
            shape::Request::SetControls { x, y } => with_data(surface, |d| {
                d.pending.controls = Some((x, y));
                d.dirty = true;
            }),
            shape::Request::Destroy => {}
        }
    }

    fn destroyed(&self, _: &mut Comp, _: ClientId, _: &RougeWindowShapeV1) {
        // A client that goes without destroying it: the same as destroy.
        if let Some(s) = self.0.as_ref().filter(|s| s.is_alive()) {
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

/// The current shape clipped to a geometry (surface-local).
fn clip(asked: &Asked, geo: Rectangle<i32, Logical>) -> Shape {
    let drag = asked.drag.as_ref().map(|rects| RegionAttributes {
        rects: rects
            .iter()
            .filter_map(|(k, r)| match k {
                RectangleKind::Add => r.intersection(geo).map(|r| (RectangleKind::Add, r)),
                RectangleKind::Subtract => Some((RectangleKind::Subtract, *r)),
            })
            .collect(),
    });
    let controls = asked.controls.map(|(x, y)| {
        let x = x.clamp(geo.loc.x, (geo.loc.x + geo.size.w - CONTROLS_W).max(geo.loc.x));
        let top = (y - CONTROLS_H / 2).clamp(geo.loc.y, (geo.loc.y + geo.size.h - CONTROLS_H).max(geo.loc.y));
        Point::from((x, top))
    });
    Shape { radius: asked.radius, drag, controls }
}


impl Comp {
    /// At a toplevel's commit: the pending shape becomes current, clipped
    /// to the window geometry (and clipped again when that changes).
    pub fn shape_commit(&mut self, w: &Window) {
        let Some(tl) = w.toplevel() else { return };
        let geo = w.geometry();
        let changed = with_data(tl.wl_surface(), |d| {
            if d.dirty {
                d.dirty = false;
                if d.dropped {
                    d.dropped = false;
                    d.asked = None;
                    d.current = None;
                } else {
                    d.asked = Some(d.pending.clone());
                }
            } else if d.clipped_to == geo || d.asked.is_none() {
                return false;
            }
            d.current = d.asked.as_ref().map(|a| clip(a, geo));
            d.clipped_to = geo;
            d.recomputes += 1;
            true
        });
        if changed {
            self.schedule_redraw();
        }
    }

    /// A window's shape, unless it has the compositor's server frame.
    pub fn shape_of(&self, w: &Window) -> Option<Shape> {
        let tl = w.toplevel()?;
        if crate::decorations::decorated(tl) {
            return None;
        }
        with_data(tl.wl_surface(), |d| d.current.clone())
    }

    /// For the `windows` report: the shape as current (surface-local), and
    /// how many times one was made current.
    pub fn shape_report(&self, w: &Window) -> serde_json::Value {
        let Some(tl) = w.toplevel() else { return serde_json::Value::Null };
        with_data(tl.wl_surface(), |d| match &d.current {
            None => serde_json::json!({"recomputes": d.recomputes}),
            Some(s) => serde_json::json!({
                "radius": s.radius,
                "drag": s.drag.as_ref().map(|r| r.rects.iter().filter(|(k, _)| matches!(k, RectangleKind::Add))
                    .map(|(_, r)| [r.loc.x, r.loc.y, r.size.w, r.size.h]).collect::<Vec<_>>()),
                "controls": s.controls.map(|p| [p.x, p.y + CONTROLS_H / 2]),
                "recomputes": d.recomputes,
            }),
        })
    }

    /// Whether a press at `pos` (global) is in a window's drag region:
    /// inside its window geometry and its region, not fullscreen.
    pub fn in_drag_region(&self, w: &Window, pos: Point<f64, Logical>) -> bool {
        let Some(tl) = w.toplevel() else { return false };
        if tl.with_pending_state(|s| s.states.contains(smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State::Fullscreen)) {
            return false;
        }
        let Some(shape) = self.shape_of(w) else { return false };
        let Some(region) = shape.drag else { return false };
        let Some(loc) = self.space.element_location(w) else { return false };
        let geo = w.geometry();
        let local = (pos - (loc - geo.loc).to_f64()).to_i32_floor::<i32>();
        Rectangle::new(geo.loc, geo.size).contains(local) && region.contains(local)
    }
}
