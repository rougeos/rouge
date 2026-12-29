//! `rouge_material_v1` (T530; docs/proposals/blur-behind.md; the protocol in
//! protocols/rouge-material-v1.xml): a surface marks the parts of itself
//! that are the material, and the compositor draws a blur of what is behind
//! them (blur.rs), and over the blur the fill the client asked for, tinted
//! (fill.rs). All of the protocol's handling is here; the scene asks through
//! `rects_of`, `fill_of` and `tint_of`.
//!
//! - **Any surface** may have one; the scene draws a toplevel's own
//!   surface's, a popup's and a layer surface's (render.rs), a subsurface's
//!   not yet. Every client may bind it: it describes only its own surfaces.
//! - **Double-buffered** in the surface's cached state (Smithay's), so it
//!   applies at the surface's commit, with its parent's for a synchronized
//!   subsurface.
//! - **Bounds where it enters**: at most `RECTS_MAX` rectangles a set (an
//!   array that is not whole rectangles, or longer, is `too_many`), a radius
//!   at most `RADIUS_MAX` points (`bad_radius`), every coordinate brought
//!   into ±`SANE`, rectangles with no area dropped. A second object for a
//!   surface is `already_has`; a request after the surface is gone, `gone`.
//!   A fill is one number, any of which is a color. A tint's opacity is at
//!   most 255 (`bad_tint`), and only the shell's to tell (`not_shell`).
//! - **The state event**: whether the compositor draws the blur (`drawn`),
//!   sent at bind and at every change (`set_drawn`).

use std::{
    collections::HashMap,
    num::NonZeroU8,
    sync::atomic::{AtomicBool, Ordering},
};

use smithay::{
    reexports::wayland_server::{
        Client, DataInit, DisplayHandle, New, Resource, Weak,
        backend::{ClientId, GlobalId, ObjectId},
        protocol::wl_surface::WlSurface,
    },
    wayland::{
        Dispatch2, GlobalDispatch2,
        compositor::{Cacheable, with_states},
    },
};

use crate::fill::Tone;
use crate::state::Comp;

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;
    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-material-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/rouge-material-v1.xml");
}
use proto::{
    rouge_material_manager_v1::{self as mgr, RougeMaterialManagerV1},
    rouge_material_v1::{self as mat, RougeMaterialV1},
};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-material-v1.xml");

/// The most rectangles a set may hold.
pub const RECTS_MAX: usize = 16;
/// The largest corner radius, in points.
pub const RADIUS_MAX: i32 = 32;
/// The range a coordinate the client gives is brought into.
pub const SANE: i64 = 65536;

/// One part of a surface that is the material: surface-local points, not
/// empty, inside ±SANE, its radius 0 to `RADIUS_MAX`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Part {
    pub x0: i64,
    pub y0: i64,
    pub x1: i64,
    pub y1: i64,
    pub radius: i64,
}

impl Part {
    /// Normalized from what the client sent; None when it has no area.
    fn new(x: i32, y: i32, w: i32, h: i32, radius: i32) -> Option<Part> {
        let c = |v: i64| v.clamp(-SANE, SANE);
        let (x, y, w, h) = (x as i64, y as i64, w as i64, h as i64);
        if w <= 0 || h <= 0 {
            return None;
        }
        let p = Part { x0: c(x), y0: c(y), x1: c(x + w), y1: c(y + h), radius: radius as i64 };
        (p.x1 > p.x0 && p.y1 > p.y0).then_some(p)
    }

    /// Intersected with (0, 0)–(w, h), its radius bounded by half its
    /// smaller side; None when nothing is left.
    pub fn within(&self, w: i64, h: i64) -> Option<Part> {
        let mut p = Part { x0: self.x0.max(0), y0: self.y0.max(0), x1: self.x1.min(w), y1: self.y1.min(h), radius: self.radius };
        if p.x1 <= p.x0 || p.y1 <= p.y0 {
            return None;
        }
        p.radius = p.radius.min((p.x1 - p.x0) / 2).min((p.y1 - p.y0) / 2).max(0);
        Some(p)
    }
}

/// A surface's material, double-buffered (Smithay's cached state): the
/// parts as set (none: no material), the color the compositor fills them
/// with (none: the client paints its own), and the opacity of the tint the client
/// paints itself, which the blur follows (none: it is whole in the parts).
#[derive(Clone, Default, Debug)]
pub struct MaterialCached {
    pub parts: Option<Vec<Part>>,
    pub fill: Option<Tone>,
    pub tint: Option<NonZeroU8>,
}

impl Cacheable for MaterialCached {
    fn commit(&mut self, _dh: &DisplayHandle) -> Self {
        self.clone()
    }

    fn merge_into(self, into: &mut Self, _dh: &DisplayHandle) {
        *into = self;
    }
}

/// Whether a surface has a material object (one at a time).
#[derive(Default)]
struct HasObject(AtomicBool);

/// The parts of a surface that are the material now (its committed state),
/// or None.
pub fn rects_of(surface: &WlSurface) -> Option<Vec<Part>> {
    with_states(surface, |s| s.cached_state.get::<MaterialCached>().current().parts.clone()).filter(|p| !p.is_empty())
}

/// The color a surface asked its material to be filled with (its committed
/// state; fill.rs), or None; none while its blur follows its own tint.
pub fn fill_of(surface: &WlSurface) -> Option<Tone> {
    with_states(surface, |s| {
        let mut cached = s.cached_state.get::<MaterialCached>();
        let now = cached.current();
        now.fill.filter(|_| now.tint.is_none())
    })
}

/// The opacity of the tint a surface paints itself, which its blur follows (its committed state;
/// blur.rs, `Follow`), or None.
pub fn tint_of(surface: &WlSurface) -> Option<NonZeroU8> {
    with_states(surface, |s| s.cached_state.get::<MaterialCached>().current().tint)
}

pub struct MaterialGlobal {
    _global: GlobalId,
    /// The managers bound, by id, to tell each of a change of state: one
    /// added at its bind, removed at its destruction (the client's too).
    managers: HashMap<ObjectId, RougeMaterialManagerV1>,
    /// Whether the blur is drawn (the state event).
    pub drawn: bool,
    /// It is not drawn because it failed (render.rs), not by the desktop's choice: drawn again
    /// when the blur comes back.
    pub off_for_failure: bool,
}

impl MaterialGlobal {
    pub fn new(dh: &DisplayHandle, drawn: bool) -> MaterialGlobal {
        MaterialGlobal { _global: dh.create_global::<Comp, RougeMaterialManagerV1, _>(3, MaterialManagerGlobal), managers: HashMap::new(), drawn, off_for_failure: false }
    }

    /// The blur is drawn, or no longer: every manager is told (once a
    /// change).
    pub fn set_drawn(&mut self, drawn: bool) {
        if self.drawn == drawn {
            return;
        }
        self.drawn = drawn;
        for m in self.managers.values() {
            m.state(u32::from(drawn));
        }
    }
}

pub struct MaterialManagerGlobal;
pub struct MaterialManagerData;
/// A material object's surface (weak: the object is inert once it goes).
pub struct MaterialObject(Option<Weak<WlSurface>>);

impl GlobalDispatch2<RougeMaterialManagerV1, Comp> for MaterialManagerGlobal {
    fn bind(&self, state: &mut Comp, _: &DisplayHandle, _: &Client, res: New<RougeMaterialManagerV1>, init: &mut DataInit<'_, Comp>) {
        let m = init.init(res, MaterialManagerData);
        m.state(u32::from(state.material_global.drawn));
        state.material_global.managers.insert(m.id(), m);
    }
}

/// One line for a protocol error, naming the client.
fn violation<R: Resource>(res: &R, code: u32, name: &str, msg: &str) {
    let who = res.client().map_or_else(|| "a client".to_string(), |c| format!("client {:?}", c.id()));
    tracing::warn!("material: {who}: protocol error {name}: {msg}");
    res.post_error(code, msg.to_string());
}

impl Dispatch2<RougeMaterialManagerV1, Comp> for MaterialManagerData {
    fn request(
        &self,
        _: &mut Comp,
        _: &Client,
        res: &RougeMaterialManagerV1,
        req: mgr::Request,
        _: &DisplayHandle,
        init: &mut DataInit<'_, Comp>,
    ) {
        match req {
            mgr::Request::Destroy => {}
            mgr::Request::GetMaterial { id, surface } => {
                let taken = with_states(&surface, |s| {
                    let has = s.data_map.get_or_insert_threadsafe(HasObject::default);
                    has.0.swap(true, Ordering::Relaxed)
                });
                if taken {
                    init.init(id, MaterialObject(None));
                    violation(res, mgr::Error::AlreadyHas as u32, "already_has", "the surface already has a material object");
                    return;
                }
                init.init(id, MaterialObject(Some(surface.downgrade())));
            }
        }
    }

    fn destroyed(&self, state: &mut Comp, _: ClientId, m: &RougeMaterialManagerV1) {
        state.material_global.managers.remove(&m.id());
    }
}

/// The rectangles of a `set_rects` array, or why not.
fn parse(rects: &[u8]) -> Result<Vec<Part>, (u32, &'static str, &'static str)> {
    const REC: usize = 5 * 4;
    if !rects.len().is_multiple_of(REC) || rects.len() / REC > RECTS_MAX {
        return Err((mat::Error::TooMany as u32, "too_many", "an array that is not whole rectangles, or more than 16"));
    }
    let mut out = Vec::with_capacity(rects.len() / REC);
    for rec in rects.as_chunks::<REC>().0 {
        let v = |i: usize| i32::from_ne_bytes([rec[4 * i], rec[4 * i + 1], rec[4 * i + 2], rec[4 * i + 3]]);
        let r = v(4);
        if !(0..=RADIUS_MAX).contains(&r) {
            return Err((mat::Error::BadRadius as u32, "bad_radius", "a radius outside 0 to 32 points"));
        }
        if let Some(p) = Part::new(v(0), v(1), v(2), v(3), r) {
            out.push(p);
        }
    }
    Ok(out)
}

/// A `set_tint`'s surface and opacity (0: none), or why not: who asks first, then the surface, as for
/// every request, then the number.
fn tint<S>(opacity: u32, is_shell: bool, surface: Option<S>) -> Result<(S, Option<NonZeroU8>), (u32, &'static str, &'static str)> {
    if !is_shell {
        return Err((mat::Error::NotShell as u32, "not_shell", "only the desktop's shell has a blur that follows its tint"));
    }
    let surface = surface.ok_or((mat::Error::Gone as u32, "gone", "the surface is gone"))?;
    match u8::try_from(opacity) {
        Ok(v) => Ok((surface, NonZeroU8::new(v))),
        Err(_) => Err((mat::Error::BadTint as u32, "bad_tint", "a tint's opacity past 255")),
    }
}

impl Dispatch2<RougeMaterialV1, Comp> for MaterialObject {
    fn request(&self, _: &mut Comp, client: &Client, res: &RougeMaterialV1, req: mat::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        let surface = self.0.as_ref().and_then(|w| w.upgrade().ok());
        match req {
            // A destructor: `destroyed` follows at once and forgets it, once.
            mat::Request::Destroy => {}
            mat::Request::SetRects { rects } => {
                let Some(surface) = surface else {
                    violation(res, mat::Error::Gone as u32, "gone", "the surface is gone");
                    return;
                };
                match parse(&rects) {
                    Ok(parts) => with_states(&surface, |s| {
                        s.cached_state.get::<MaterialCached>().pending().parts = (!parts.is_empty()).then_some(parts);
                    }),
                    Err((code, name, msg)) => violation(res, code, name, msg),
                }
            }
            // Any number is a color: nothing to refuse.
            mat::Request::SetFill { rgba } => match surface {
                Some(surface) => with_states(&surface, |s| {
                    s.cached_state.get::<MaterialCached>().pending().fill = Tone::of(rgba);
                }),
                None => violation(res, mat::Error::Gone as u32, "gone", "the surface is gone"),
            },
            mat::Request::SetTint { opacity } => match tint(opacity, crate::shell::is_shell(client), surface) {
                Ok((surface, tint)) => with_states(&surface, |s| {
                    s.cached_state.get::<MaterialCached>().pending().tint = tint;
                }),
                Err((code, name, msg)) => violation(res, code, name, msg),
            },
        }
    }

    fn destroyed(&self, _: &mut Comp, _: ClientId, _: &RougeMaterialV1) {
        // A client that goes without destroying it: the same as destroy (its
        // surfaces go with it anyway).
        if let Some(s) = self.0.as_ref().and_then(|w| w.upgrade().ok()) {
            forget(&s);
        }
    }
}

/// The object goes: no material at the surface's next commit, and the
/// surface may get a new object.
fn forget(surface: &WlSurface) {
    with_states(surface, |s| {
        if let Some(has) = s.data_map.get::<HasObject>() {
            has.0.store(false, Ordering::Relaxed);
        }
        *s.cached_state.get::<MaterialCached>().pending() = MaterialCached::default();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(v: &[i32]) -> Vec<u8> {
        v.iter().flat_map(|x| x.to_ne_bytes()).collect()
    }

    #[test]
    fn rects_are_bounded_where_they_enter() {
        assert!(parse(&bytes(&[0, 0, 10, 10])).is_err());
        assert_eq!(parse(&bytes(&[0, 0, 10, 10, 33])).unwrap_err().1, "bad_radius");
        assert_eq!(parse(&bytes(&[0, 0, 10, 10, -1])).unwrap_err().1, "bad_radius");
        let many: Vec<i32> = (0..17).flat_map(|_| [0, 0, 1, 1, 0]).collect();
        assert_eq!(parse(&bytes(&many)).unwrap_err().1, "too_many");
        // Past the range on the right, and empty: both dropped, no overflow.
        assert!(parse(&bytes(&[i32::MAX, i32::MIN, i32::MAX, i32::MAX, 4, 0, 0, 0, 5, 0])).unwrap().is_empty());
        let p = parse(&bytes(&[i32::MIN, i32::MIN, i32::MAX, i32::MAX, 0])).unwrap()[0];
        assert_eq!(p, Part { x0: -SANE, y0: -SANE, x1: -1, y1: -1, radius: 0 });
        let p = parse(&bytes(&[-5, -5, 20, 20, 32])).unwrap()[0];
        assert_eq!(p.within(10, 8), Some(Part { x0: 0, y0: 0, x1: 10, y1: 8, radius: 4 }));
        assert_eq!(p.within(-1, 8), None);
    }

    #[test]
    fn a_tint_is_bounded_where_it_enters() {
        let there = Some(());
        assert_eq!(tint(0, true, there).unwrap().1, None);
        assert_eq!(tint(1, true, there).unwrap().1.map(NonZeroU8::get), Some(1));
        assert_eq!(tint(255, true, there).unwrap().1.map(NonZeroU8::get), Some(255));
        assert_eq!(tint(256, true, there).unwrap_err().1, "bad_tint");
        assert_eq!(tint(u32::MAX, true, there).unwrap_err().1, "bad_tint");
        for opacity in [0, 214, u32::MAX] {
            assert_eq!(tint::<()>(opacity, true, None).unwrap_err().1, "gone");
            // Of an app, whatever it asks.
            assert_eq!(tint(opacity, false, there).unwrap_err().1, "not_shell");
            assert_eq!(tint::<()>(opacity, false, None).unwrap_err().1, "not_shell");
        }
    }
}
