//! `rouge_shell_piece_v1` (T573; the protocol in
//! protocols/rouge-shell-piece-v1.xml): a piece of the shell says which part
//! of its layer surface it draws into, and the compositor draws nothing of
//! the surface outside it. The menu bar's surface reaches 98 points below the
//! bar, for the pill that grows from it; without this, every row of that clear
//! part is blended wherever the screen under it changes.
//!
//! - **The shell's only.** The global is seen and bound only by a connection
//!   the compositor made for a process it started (`shell::is_shell`).
//! - **A limit, never trusted.** The rectangles cut the surface's tree (the
//!   surface and its subsurfaces, not its popups) when it is drawn: what the
//!   piece draws outside them is not drawn. Input is untouched (the input
//!   region decides it).
//! - **Numbers the client chooses** are brought into ±`SANE` where they
//!   enter; empty and negative rectangles are dropped; the rest are
//!   intersected with the layer's size each time it is drawn, and every sum is
//!   made in 64 bits or on values already in range.
//! - **Bounded.** More than `RECTS_MAX` rectangles is the whole surface; an
//!   array that is not whole rectangles is `bad_rects`; a surface that is not
//!   a layer surface is `bad_surface`. The rectangles are made disjoint when
//!   drawn, at most `PARTS_MAX` parts (past that, the whole surface: never a
//!   wrong picture, only the cost this saves).
//! - **Pending until the commit.** A request only replaces the pending set;
//!   the surface's commit makes it current once, if it changed (`recomputes`
//!   counts it).

use std::cell::RefCell;

use smithay::{
    backend::renderer::{
        ImportAll, Renderer,
        element::{
            AsRenderElements, Element, Id, Kind,
            surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
            utils::CropRenderElement,
        },
    },
    desktop::LayerSurface,
    reexports::wayland_server::{
        Client, DataInit, DisplayHandle, New, Resource,
        backend::GlobalId,
        protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Physical, Point, Rectangle, Scale, Size},
    wayland::{
        Dispatch2, GlobalDispatch2,
        compositor::{TraversalAction, get_role, with_states, with_surface_tree_downward},
        shell::wlr_layer::LAYER_SURFACE_ROLE,
    },
};

use crate::state::Comp;

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;
    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-shell-piece-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/rouge-shell-piece-v1.xml");
}
use proto::rouge_shell_piece_v1::{self as piece, RougeShellPieceV1};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-shell-piece-v1.xml");

/// The most rectangles a piece may declare; more is the whole surface.
pub const RECTS_MAX: usize = 8;
/// The most disjoint parts drawn; more is the whole surface.
pub const PARTS_MAX: usize = 32;
/// The range a coordinate the client gives is brought into.
pub const SANE: i64 = 65536;

/// A declared rectangle, normalized: inside ±SANE, not empty.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rect {
    x0: i64,
    y0: i64,
    x1: i64,
    y1: i64,
}

impl Rect {
    fn new(x: i32, y: i32, w: i32, h: i32) -> Option<Rect> {
        let (x, y, w, h) = (x as i64, y as i64, w as i64, h as i64);
        if w <= 0 || h <= 0 {
            return None;
        }
        let c = |v: i64| v.clamp(-SANE, SANE);
        let r = Rect { x0: c(x), y0: c(y), x1: c(x + w), y1: c(y + h) };
        (r.x1 > r.x0 && r.y1 > r.y0).then_some(r)
    }

    /// Intersected with (0, 0)–(w, h).
    fn within(&self, w: i64, h: i64) -> Option<Rect> {
        let r = Rect { x0: self.x0.max(0), y0: self.y0.max(0), x1: self.x1.min(w), y1: self.y1.min(h) };
        (r.x1 > r.x0 && r.y1 > r.y0).then_some(r)
    }
}

/// What a request's array says: `Err` for a length that is not whole
/// rectangles; `Ok(None)` for the whole surface (empty, or more than
/// `RECTS_MAX`); else the rectangles kept.
pub fn parse(bytes: &[u8]) -> Result<Option<Vec<Rect>>, ()> {
    if bytes.len() % 16 != 0 {
        return Err(());
    }
    let n = bytes.len() / 16;
    if n == 0 || n > RECTS_MAX {
        return Ok(None);
    }
    let int = |i: usize| i32::from_ne_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    Ok(Some((0..n).filter_map(|k| Rect::new(int(k * 16), int(k * 16 + 4), int(k * 16 + 8), int(k * 16 + 12))).collect()))
}

/// Kept on the surface, gone with it.
#[derive(Default)]
struct DrawnData {
    /// The set asked since the last commit, if any: `Some(None)` is the
    /// whole surface.
    pending: Option<Option<Vec<Rect>>>,
    /// The set drawn: `None` is the whole surface.
    current: Option<Vec<Rect>>,
    recomputes: u64,
}

fn with_data<T>(surface: &WlSurface, f: impl FnOnce(&mut DrawnData) -> T) -> T {
    with_states(surface, |s| {
        s.data_map.insert_if_missing(|| RefCell::new(DrawnData::default()));
        f(&mut s.data_map.get::<RefCell<DrawnData>>().unwrap().borrow_mut())
    })
}

pub struct DrawnGlobal {
    _global: GlobalId,
}

impl DrawnGlobal {
    pub fn new(dh: &DisplayHandle) -> DrawnGlobal {
        DrawnGlobal { _global: dh.create_global::<Comp, RougeShellPieceV1, _>(1, PieceGlobal) }
    }
}

pub struct PieceGlobal;
pub struct PieceData;

impl GlobalDispatch2<RougeShellPieceV1, Comp> for PieceGlobal {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<RougeShellPieceV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, PieceData);
    }

    /// The shell's processes only.
    fn can_view(&self, client: &Client) -> bool {
        crate::shell::is_shell(client)
    }
}

/// One line for a protocol error, naming the client.
fn violation<R: Resource>(res: &R, code: u32, name: &str, msg: &str) {
    let who = res.client().map_or_else(|| "a client".to_string(), |c| format!("client {:?}", c.id()));
    tracing::warn!("shell piece: {who}: protocol error {name}: {msg}");
    res.post_error(code, msg.to_string());
}

impl Dispatch2<RougeShellPieceV1, Comp> for PieceData {
    fn request(&self, _: &mut Comp, _: &Client, res: &RougeShellPieceV1, req: piece::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        match req {
            piece::Request::Destroy => {}
            piece::Request::SetDrawn { surface, rects } => {
                if get_role(&surface) != Some(LAYER_SURFACE_ROLE) {
                    violation(res, piece::Error::BadSurface as u32, "bad_surface", "the surface has no layer-shell role");
                    return;
                }
                let Ok(set) = parse(&rects) else {
                    violation(res, piece::Error::BadRects as u32, "bad_rects", "the array's length is not a multiple of 16 bytes");
                    return;
                };
                with_data(&surface, |d| d.pending = Some(set));
            }
        }
    }
}

/// At a surface's commit: the pending set becomes current, if one was asked
/// and it differs. True when what is drawn changed.
pub fn commit(surface: &WlSurface) -> bool {
    // Read without inserting: only set_drawn adds the entry, so a surface
    // that never declared costs a lookup here and nothing else.
    with_states(surface, |s| {
        let Some(cell) = s.data_map.get::<RefCell<DrawnData>>() else { return false };
        let d = &mut *cell.borrow_mut();
        let Some(set) = d.pending.take() else { return false };
        if d.current == set {
            return false;
        }
        d.current = set;
        d.recomputes += 1;
        true
    })
}

/// A surface's data, read without inserting.
fn read<T>(surface: &WlSurface, f: impl FnOnce(&DrawnData) -> T) -> Option<T> {
    with_states(surface, |s| s.data_map.get::<RefCell<DrawnData>>().map(|c| f(&c.borrow())))
}

/// The part to draw of a layer of `size` (points), in the pass's pixels from
/// the layer's place `loc`: disjoint rectangles; `None` for the whole
/// surface. Empty when nothing declared lies inside the surface.
fn parts(surface: &WlSurface, size: Size<i32, Logical>, loc: Point<i32, Physical>, scale: f64) -> Option<Vec<Rectangle<i32, Physical>>> {
    let rects = read(surface, |d| d.current.clone())??;
    let (w, h) = (size.w.max(0) as i64, size.h.max(0) as i64);
    // Each edge outward to whole pixels: a piece's own edge is never cut.
    let px = |v: i64, out: bool| {
        let p = v as f64 * scale;
        (if out { p.ceil() } else { p.floor() }) as i32
    };
    let mut parts: Vec<Rectangle<i32, Physical>> = Vec::new();
    for r in rects.iter().filter_map(|r| r.within(w, h)) {
        let (x0, y0) = (loc.x.saturating_add(px(r.x0, false)), loc.y.saturating_add(px(r.y0, false)));
        let (x1, y1) = (loc.x.saturating_add(px(r.x1, true)), loc.y.saturating_add(px(r.y1, true)));
        let rect = Rectangle::<i32, Physical>::new((x0, y0).into(), (x1.saturating_sub(x0), y1.saturating_sub(y0)).into());
        // Disjoint, so that no pixel is blended twice.
        let new = Rectangle::subtract_rects_many([rect], parts.iter().copied());
        parts.extend(new.into_iter().filter(|p| !p.is_empty()));
        if parts.len() > PARTS_MAX {
            return None;
        }
    }
    Some(parts)
}

/// A layer's elements as `LayerSurface::render_elements` gives them (its
/// popups first, above it), with its own tree cut to what it declared. The
/// whole surface when it declared nothing.
pub fn layer_elements<R>(r: &mut R, l: &LayerSurface, size: Size<i32, Logical>, loc: Point<i32, Physical>, scale: f64) -> Drawn<R>
where
    R: Renderer + ImportAll,
    R::TextureId: Clone + Send + 'static,
{
    let all = l.render_elements::<WaylandSurfaceRenderElement<R>>(r, loc, Scale::from(scale), 1.0);
    let Some(parts) = parts(l.wl_surface(), size, loc, scale) else { return Drawn::Whole(all) };
    // The tree's surfaces; every other element is a popup's.
    let mut tree: Vec<Id> = Vec::new();
    with_surface_tree_downward(l.wl_surface(), (), |_, _, _| TraversalAction::DoChildren(()), |s, _, _| tree.push(Id::from_wayland_resource(s)), |_, _, _| true);
    let popups: Vec<_> = all.into_iter().filter(|e| !tree.contains(e.id())).collect();
    // The elements are not Clone: the tree is taken once a part (each only
    // refers to its surface's texture), as frames are cut (render.rs).
    let mut cut = Vec::new();
    for p in &parts {
        let elements = render_elements_from_surface_tree::<R, WaylandSurfaceRenderElement<R>>(r, l.wl_surface(), loc, scale, 1.0, Kind::Unspecified);
        cut.extend(elements.into_iter().filter_map(|e| CropRenderElement::from_element(e, scale, *p)));
    }
    Drawn::Cut { popups, cut }
}

pub enum Drawn<R: Renderer> {
    Whole(Vec<WaylandSurfaceRenderElement<R>>),
    Cut { popups: Vec<WaylandSurfaceRenderElement<R>>, cut: Vec<CropRenderElement<WaylandSurfaceRenderElement<R>>> },
}

/// For the layers' report: the set declared (points, intersected with the
/// layer's size), and how many times one was made current. `null` for the
/// whole surface; `[]` for a set whose rectangles all fell away (nothing is
/// drawn).
pub fn report(surface: &WlSurface, size: Size<i32, Logical>) -> serde_json::Value {
    let (current, recomputes) = read(surface, |d| (d.current.clone(), d.recomputes)).unwrap_or((None, 0));
    let (w, h) = (size.w.max(0) as i64, size.h.max(0) as i64);
    let drawn = current.map(|rects| rects.iter().filter_map(|r| r.within(w, h)).map(|r| serde_json::json!([r.x0, r.y0, r.x1 - r.x0, r.y1 - r.y0])).collect::<Vec<_>>());
    serde_json::json!({"drawn": drawn, "recomputes": recomputes})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(rects: &[[i32; 4]]) -> Vec<u8> {
        rects.iter().flatten().flat_map(|v| v.to_ne_bytes()).collect()
    }

    #[test]
    fn whole_rectangles_only() {
        assert_eq!(parse(&[0; 15]), Err(()));
        assert_eq!(parse(&[0; 17]), Err(()));
        assert_eq!(parse(&bytes(&[[0, 0, 10, 10]])[..12]), Err(()));
    }

    #[test]
    fn empty_or_more_than_eight_is_the_whole_surface() {
        assert_eq!(parse(&[]), Ok(None));
        assert_eq!(parse(&bytes(&[[0, 0, 1, 1]; 9])), Ok(None));
        assert_eq!(parse(&bytes(&[[0, 0, 1, 1]; 8])).unwrap().unwrap().len(), 8);
    }

    #[test]
    fn numbers_are_brought_into_range_and_empty_ones_dropped() {
        let set = parse(&bytes(&[[0, 0, 1920, 28], [10, 10, 0, 5], [10, 10, -4, 5], [i32::MAX, i32::MIN, i32::MAX, i32::MAX], [-100, 0, i32::MAX, 3]])).unwrap().unwrap();
        assert_eq!(set[0], Rect { x0: 0, y0: 0, x1: 1920, y1: 28 });
        // The empty and the negative are gone; one past +SANE is empty once clamped.
        assert_eq!(set.len(), 2);
        assert_eq!(set[1], Rect { x0: -SANE, y0: 0, x1: SANE, y1: 3 });
        assert_eq!(set[1].within(1920, 126), Some(Rect { x0: 0, y0: 0, x1: 1920, y1: 3 }));
        assert_eq!(Rect::new(2000, 0, 10, 10).unwrap().within(1920, 126), None);
    }
}
