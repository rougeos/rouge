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
//! - **Bounded.** More than `RECTS_MAX` rectangles is the whole surface (the
//!   count is made before empty ones are dropped); an array that is not whole
//!   rectangles is `bad_rects`; a surface without the layer-shell role (a
//!   role a surface keeps for life) is `bad_surface`. The part drawn is made
//!   of horizontal bands of merged intervals, which no set of `RECTS_MAX`
//!   rectangles can make more than `PARTS_MAX` of: there is no fallback, and
//!   nothing outside the declaration is ever drawn but the fringe of outward
//!   rounding (at a fractional scale, up to one pixel past a declared edge).
//! - **Double-buffered with its commit.** The set travels in the surface's
//!   cached state (Smithay's `Cacheable`, as the surface's other
//!   double-buffered state), so a commit whose application is delayed applies
//!   its own set, never a later request's. A surface that never declared
//!   carries no state of ours: only `set_drawn` adds it.
//! - **Cheap when drawn.** One walk of the surface's tree into a set of ids;
//!   the tree's elements built once for the first part, again only for each
//!   other; the parts kept with the set, size and scale they were made for.

use std::cell::RefCell;
use std::collections::HashSet;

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
        compositor::{Cacheable, TraversalAction, get_role, with_states, with_surface_tree_downward},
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

/// The most rectangles a piece may declare; more is the whole surface. The
/// menu bar needs two (the bar, the pill's box).
pub const RECTS_MAX: usize = 4;
/// The most disjoint parts `RECTS_MAX` rectangles can make as bands: their
/// 2 × 4 horizontal edges bound 7 bands, each of at most 4 merged intervals.
pub const PARTS_MAX: usize = (2 * RECTS_MAX - 1) * RECTS_MAX;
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
    if !bytes.len().is_multiple_of(16) {
        return Err(());
    }
    let n = bytes.len() / 16;
    if n == 0 || n > RECTS_MAX {
        return Ok(None);
    }
    let int = |i: usize| i32::from_ne_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    Ok(Some((0..n).filter_map(|k| Rect::new(int(k * 16), int(k * 16 + 4), int(k * 16 + 8), int(k * 16 + 12))).collect()))
}

/// The declared set, double-buffered in the surface's cached state. In a
/// pending or queued state: the set asked since the commit before, if any. In
/// the current state: the set drawn, if one was ever made current.
/// `Some(None)` is the whole surface.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct DrawnState {
    set: Option<Option<Vec<Rect>>>,
}

impl Cacheable for DrawnState {
    fn commit(&mut self, _: &DisplayHandle) -> Self {
        DrawnState { set: self.set.take() }
    }

    /// A later state's set replaces an earlier one only where it asked one.
    fn merge_into(self, into: &mut Self, _: &DisplayHandle) {
        if self.set.is_some() {
            into.set = self.set;
        }
    }
}

impl DrawnState {
    /// What is drawn: `None` for the whole surface.
    fn drawn(&self) -> Option<Vec<Rect>> {
        self.set.clone().flatten()
    }
}

/// On a surface that declared (added by `set_drawn` only, gone with the
/// surface): what the commits made current, and the parts last made.
#[derive(Default)]
struct Declared {
    /// The set drawn as of the last commit (`None`: the whole surface).
    seen: Option<Vec<Rect>>,
    /// How many commits changed the set drawn.
    changes: u64,
    parts: Option<PartsMade>,
}

/// Parts made for a set, a layer size and a scale, from the layer's place.
struct PartsMade {
    set: Vec<Rect>,
    size: Size<i32, Logical>,
    scale: u64,
    parts: Vec<[i64; 4]>,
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
                with_states(&surface, |s| {
                    s.data_map.insert_if_missing(|| RefCell::new(Declared::default()));
                    s.cached_state.get::<DrawnState>().pending().set = Some(set);
                });
            }
        }
    }
}

/// At a surface's commit, once its cached state is applied: true when the
/// set drawn changed (the caller repaints the layer's box). A surface that
/// never declared costs one lookup.
pub fn commit(surface: &WlSurface) -> bool {
    with_states(surface, |s| {
        let Some(cell) = s.data_map.get::<RefCell<Declared>>() else { return false };
        let drawn = s.cached_state.get::<DrawnState>().current().drawn();
        let d = &mut *cell.borrow_mut();
        if d.seen == drawn {
            return false;
        }
        d.seen = drawn;
        d.changes = d.changes.saturating_add(1);
        true
    })
}

/// The layer surface object is gone (its role stays with the wl_surface for
/// life): what was declared goes with it, pending included, so that a new
/// layer surface on the same wl_surface starts whole.
pub fn forget(surface: &WlSurface) {
    with_states(surface, |s| {
        let Some(cell) = s.data_map.get::<RefCell<Declared>>() else { return };
        *cell.borrow_mut() = Declared::default();
        let mut cached = s.cached_state.get::<DrawnState>();
        *cached.pending() = DrawnState::default();
        *cached.current() = DrawnState::default();
    })
}

/// Rectangles in pixels (x0, y0, x1, y1, half-open, none empty) as
/// horizontal bands of merged intervals: disjoint, the same union, and at
/// most `(2n - 1) × n` of them for n rectangles (n edges' worth of bands, each
/// of at most n intervals). Bands with the same intervals, one under the
/// other, are joined.
fn bands(rects: &[[i64; 4]]) -> Vec<[i64; 4]> {
    let mut ys: Vec<i64> = rects.iter().flat_map(|r| [r[1], r[3]]).collect();
    ys.sort_unstable();
    ys.dedup();
    let mut out = Vec::new();
    // The band being grown: its top, its bottom, its intervals.
    type Band = (i64, i64, Vec<(i64, i64)>);
    let mut open: Option<Band> = None;
    let flush = |open: Option<Band>, out: &mut Vec<[i64; 4]>| {
        if let Some((y0, y1, xs)) = open {
            out.extend(xs.into_iter().map(|(x0, x1)| [x0, y0, x1, y1]));
        }
    };
    for w in ys.windows(2) {
        let (y0, y1) = (w[0], w[1]);
        let mut xs: Vec<(i64, i64)> = rects.iter().filter(|r| r[1] <= y0 && r[3] >= y1).map(|r| (r[0], r[2])).collect();
        xs.sort_unstable();
        let mut merged: Vec<(i64, i64)> = Vec::with_capacity(xs.len());
        for (x0, x1) in xs {
            match merged.last_mut() {
                Some(last) if x0 <= last.1 => last.1 = last.1.max(x1),
                _ => merged.push((x0, x1)),
            }
        }
        match &mut open {
            Some((_, bottom, xs)) if *bottom == y0 && *xs == merged => *bottom = y1,
            _ => {
                flush(open.take(), &mut out);
                if !merged.is_empty() {
                    open = Some((y0, y1, merged));
                }
            }
        }
    }
    flush(open, &mut out);
    out
}

/// The part to draw of a layer of `size` (points), in the pass's pixels from
/// the layer's place `loc`: disjoint rectangles, at most `PARTS_MAX`; `None`
/// for the whole surface. Empty when nothing declared lies inside the
/// surface. `scale` is the compositor's own for the pass (the output's, or
/// the shrink way's), never a client's number.
fn parts(surface: &WlSurface, size: Size<i32, Logical>, loc: Point<i32, Physical>, scale: f64) -> Option<Vec<Rectangle<i32, Physical>>> {
    debug_assert!(scale.is_finite() && scale > 0.0, "the pass's scale is finite and positive");
    let local = with_states(surface, |s| {
        let cell = s.data_map.get::<RefCell<Declared>>()?;
        let set = s.cached_state.get::<DrawnState>().current().drawn()?;
        let d = &mut *cell.borrow_mut();
        if let Some(m) = &d.parts
            && m.set == set
            && m.size == size
            && m.scale == scale.to_bits()
        {
            return Some(m.parts.clone());
        }
        let parts = local_parts(&set, size, scale);
        d.parts = Some(PartsMade { set, size, scale: scale.to_bits(), parts: parts.clone() });
        Some(parts)
    })?;
    Some(placed(&local, loc))
}

/// A set's parts on a layer of `size` at `scale`, in pixels from the
/// layer's place.
fn local_parts(set: &[Rect], size: Size<i32, Logical>, scale: f64) -> Vec<[i64; 4]> {
    let (w, h) = (size.w.max(0) as i64, size.h.max(0) as i64);
    // Each edge outward to whole pixels: a piece's own edge is never cut.
    // The edges are within 0 to SANE points, so the products are exact at
    // a scale of a few binary digits, and at any other at most one pixel out.
    let px = |v: i64, out: bool| {
        let p = v as f64 * scale;
        (if out { p.ceil() } else { p.floor() }) as i64
    };
    let rects: Vec<[i64; 4]> =
        set.iter().filter_map(|r| r.within(w, h)).map(|r| [px(r.x0, false), px(r.y0, false), px(r.x1, true), px(r.y1, true)]).filter(|r| r[2] > r[0] && r[3] > r[1]).collect();
    let parts = bands(&rects);
    debug_assert!(parts.len() <= PARTS_MAX);
    parts
}

/// Parts from the layer's place `loc`, narrowed to the pass's pixels.
fn placed(local: &[[i64; 4]], loc: Point<i32, Physical>) -> Vec<Rectangle<i32, Physical>> {
    let narrow = |v: i64| v.clamp(i32::MIN as i64, i32::MAX as i64) as i32;
    let (lx, ly) = (loc.x as i64, loc.y as i64);
    local
        .iter()
        .map(|[x0, y0, x1, y1]| {
            let (x0, y0, x1, y1) = (narrow(lx + x0), narrow(ly + y0), narrow(lx + x1), narrow(ly + y1));
            Rectangle::new((x0, y0).into(), (x1 - x0, y1 - y0).into())
        })
        .filter(|r| !r.is_empty())
        .collect()
}

/// A layer's elements as `LayerSurface::render_elements` gives them (its
/// popups first, above it), with its own tree cut to what it declared. The
/// whole surface when it declared nothing.
pub fn layer_elements<R>(r: &mut R, l: &LayerSurface, size: Size<i32, Logical>, loc: Point<i32, Physical>, scale: f64) -> Drawn<R>
where
    R: Renderer + ImportAll,
    R::TextureId: Clone + 'static,
{
    let Some(parts) = parts(l.wl_surface(), size, loc, scale) else {
        return Drawn::Whole(l.render_elements::<WaylandSurfaceRenderElement<R>>(r, loc, Scale::from(scale), 1.0));
    };
    // Built once: the popups (above), then the tree's own.
    let all = l.render_elements::<WaylandSurfaceRenderElement<R>>(r, loc, Scale::from(scale), 1.0);
    // The tree's surfaces; every other element is a popup's.
    let mut tree: HashSet<Id> = HashSet::new();
    with_surface_tree_downward(
        l.wl_surface(),
        (),
        |_, _, _| TraversalAction::DoChildren(()),
        |s, _, _| {
            tree.insert(Id::from_wayland_resource(s));
        },
        |_, _, _| true,
    );
    let (own, popups): (Vec<_>, Vec<_>) = all.into_iter().partition(|e| tree.contains(e.id()));
    // The elements are not Clone: the tree's own, as built, for the first
    // part, built again for each other (each only refers to its surface's
    // texture), as frames are cut (render.rs).
    let mut own = Some(own);
    let mut cut = Vec::new();
    for p in &parts {
        let elements = own
            .take()
            .unwrap_or_else(|| render_elements_from_surface_tree::<R, WaylandSurfaceRenderElement<R>>(r, l.wl_surface(), loc, scale, 1.0, Kind::Unspecified));
        cut.extend(elements.into_iter().filter_map(|e| CropRenderElement::from_element(e, scale, *p)));
    }
    Drawn::Cut { popups, cut }
}

pub enum Drawn<R: Renderer> {
    Whole(Vec<WaylandSurfaceRenderElement<R>>),
    Cut { popups: Vec<WaylandSurfaceRenderElement<R>>, cut: Vec<CropRenderElement<WaylandSurfaceRenderElement<R>>> },
}

/// For the layers' report: the set drawn (points, intersected with the
/// layer's size), how many commits changed it, and the number of parts it
/// was last drawn as (`null` before it is drawn). `null` for the whole
/// surface; `[]` for a set none of whose rectangles has an area inside the
/// surface (nothing is drawn).
pub fn report(surface: &WlSurface, size: Size<i32, Logical>) -> serde_json::Value {
    let (current, changes, parts) = with_states(surface, |s| {
        let d = s.data_map.get::<RefCell<Declared>>()?.borrow();
        let set = s.cached_state.get::<DrawnState>().current().drawn();
        // The parts last drawn, when they were made for the set drawn now.
        let parts = d.parts.as_ref().filter(|m| Some(&m.set) == set.as_ref()).map(|m| m.parts.len());
        Some((set, d.changes, parts))
    })
    .unwrap_or((None, 0, None));
    let (w, h) = (size.w.max(0) as i64, size.h.max(0) as i64);
    let drawn = current.map(|rects| rects.iter().filter_map(|r| r.within(w, h)).map(|r| serde_json::json!([r.x0, r.y0, r.x1 - r.x0, r.y1 - r.y0])).collect::<Vec<_>>());
    serde_json::json!({"drawn": drawn, "changes": changes, "parts": parts})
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
    fn empty_or_more_than_four_is_the_whole_surface() {
        assert_eq!(parse(&[]), Ok(None));
        assert_eq!(parse(&bytes(&[[0, 0, 1, 1]; 5])), Ok(None));
        assert_eq!(parse(&bytes(&[[0, 0, 1, 1]; 4])).unwrap().unwrap().len(), 4);
        // The limit counts before empty ones are dropped.
        assert_eq!(parse(&bytes(&[[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 1, 1]])), Ok(None));
    }

    #[test]
    fn all_dropped_is_an_empty_part_not_the_whole_surface() {
        assert_eq!(parse(&bytes(&[[0, 0, 0, 5], [3, 3, -1, 2]])), Ok(Some(Vec::new())));
        assert_eq!(parse(&bytes(&[[100_000, 0, 10, 10]])), Ok(Some(Vec::new())));
        assert_eq!(parse(&[]), Ok(None));
        // Kept, but outside the surface: nothing of it is drawn.
        let far = parse(&bytes(&[[2000, 0, 10, 10]])).unwrap().unwrap();
        assert!(local_parts(&far, Size::from((1920, 126)), 1.0).is_empty());
    }

    #[test]
    fn numbers_are_brought_into_range_and_empty_ones_dropped() {
        let set = parse(&bytes(&[[0, 0, 1920, 28], [10, 10, 0, 5], [i32::MAX, i32::MIN, i32::MAX, i32::MAX], [-100, 0, i32::MAX, 3]])).unwrap().unwrap();
        assert_eq!(set[0], Rect { x0: 0, y0: 0, x1: 1920, y1: 28 });
        // The empty one is gone; one past +SANE is empty once clamped.
        assert_eq!(set.len(), 2);
        assert_eq!(set[1], Rect { x0: -100, y0: 0, x1: SANE, y1: 3 });
        assert_eq!(set[1].within(1920, 126), Some(Rect { x0: 0, y0: 0, x1: 1920, y1: 3 }));
        assert_eq!(Rect::new(2000, 0, 10, 10).unwrap().within(1920, 126), None);
        assert_eq!(Rect::new(-100_000, 0, 10, 10), None);
        assert_eq!(Rect::new(-100_000, 0, 200_000, 10), Some(Rect { x0: -SANE, y0: 0, x1: SANE, y1: 10 }));
        assert_eq!(Rect::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX), Some(Rect { x0: -SANE, y0: -SANE, x1: -1, y1: -1 }));
    }

    /// At every scale, fractional ones included, the parts are disjoint, not
    /// empty, and cover each declared rectangle rounded outward.
    #[test]
    fn parts_at_fractional_scales() {
        let set = [Rect { x0: 0, y0: 0, x1: 10, y1: 27 }, Rect { x0: 0, y0: 27, x1: 10, y1: 54 }, Rect { x0: 3, y0: 5, x1: 7, y1: 60 }];
        for scale in [1.0, 1.25, 1.5, 1.1, 1.15, 4.0 / 3.0, 1.75, 2.0, 3.0] {
            let parts = local_parts(&set, Size::from((40, 80)), scale);
            assert!(parts.len() <= PARTS_MAX);
            for (i, a) in parts.iter().enumerate() {
                assert!(a[2] > a[0] && a[3] > a[1], "{scale}: an empty part");
                for b in &parts[i + 1..] {
                    let apart = a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1];
                    assert!(apart, "{scale}: {a:?} and {b:?} overlap");
                }
            }
            for r in &set {
                let (x0, y0) = ((r.x0 as f64 * scale).floor() as i64, (r.y0 as f64 * scale).floor() as i64);
                let (x1, y1) = ((r.x1 as f64 * scale).ceil() as i64, (r.y1 as f64 * scale).ceil() as i64);
                let area: i64 = parts.iter().map(|p| (p[2].min(x1) - p[0].max(x0)).max(0) * (p[3].min(y1) - p[1].max(y0)).max(0)).sum();
                assert_eq!(area, (x1 - x0) * (y1 - y0), "{scale}: {r:?} not covered");
            }
        }
    }

    #[test]
    fn extreme_places_and_sizes() {
        let set = [Rect { x0: 0, y0: 0, x1: 100, y1: 28 }];
        assert!(local_parts(&set, Size::from((0, 0)), 1.0).is_empty());
        assert!(local_parts(&set, Size::from((-1, -1)), 2.0).is_empty());
        let local = local_parts(&set, Size::from((1920, 126)), 2.0);
        assert_eq!(local, vec![[0, 0, 200, 56]]);
        // Far places: narrowed into the pass's pixels, never a negative size.
        for loc in [(i32::MIN, i32::MAX), (i32::MAX - 5, 0), (i32::MAX, i32::MAX), (i32::MIN, i32::MIN)] {
            for r in placed(&local, Point::from(loc)) {
                assert!(r.size.w > 0 && r.size.h > 0, "{loc:?}: {r:?}");
                assert!(r.loc.x.checked_add(r.size.w).is_some() && r.loc.y.checked_add(r.size.h).is_some());
            }
        }
        assert_eq!(placed(&local, Point::from((i32::MAX - 5, 0))), vec![Rectangle::new((i32::MAX - 5, 0).into(), (5, 56).into())]);
    }

    /// A request's set travels with its own commit: a later request does not
    /// reach a commit queued before it.
    #[test]
    fn a_delayed_commit_applies_its_own_set() {
        let dh = smithay::reexports::wayland_server::Display::<()>::new().unwrap().handle();
        let a = Some(vec![Rect { x0: 0, y0: 0, x1: 10, y1: 10 }]);
        let b = Some(vec![Rect { x0: 0, y0: 0, x1: 20, y1: 20 }]);
        let (mut pending, mut current) = (DrawnState::default(), DrawnState::default());
        pending.set = Some(a.clone());
        let first = pending.commit(&dh);
        pending.set = Some(b.clone());
        // The first commit is applied only now, after the second request.
        first.merge_into(&mut current, &dh);
        assert_eq!(current.drawn(), a);
        // The second commit carries the second request's set.
        pending.commit(&dh).merge_into(&mut current, &dh);
        assert_eq!(current.drawn(), b);
        // A commit with no request keeps the set.
        let third = pending.commit(&dh);
        assert_eq!(third.set, None, "already taken by the commit before");
        third.merge_into(&mut current, &dh);
        assert_eq!(current.drawn(), b);
        // Two queued states merged together, then into the current: the later wins.
        pending.set = Some(None);
        let mut queued = pending.commit(&dh);
        let later = DrawnState::default();
        later.merge_into(&mut queued, &dh);
        queued.merge_into(&mut current, &dh);
        assert_eq!(current.drawn(), None);
    }

    /// A small generator, so that the cases are the same on every run.
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self, n: i64) -> i64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.0 >> 33) % n as u64) as i64
        }
    }

    const GRID: i64 = 12;

    fn mask(rects: &[[i64; 4]]) -> Vec<u8> {
        let mut m = vec![0u8; (GRID * GRID) as usize];
        for r in rects {
            for y in r[1]..r[3] {
                for x in r[0]..r[2] {
                    m[(y * GRID + x) as usize] += 1;
                }
            }
        }
        m
    }

    fn check(rects: &[[i64; 4]]) {
        let parts = bands(rects);
        assert!(parts.len() <= (2 * rects.len()).saturating_sub(1) * rects.len(), "{rects:?}: {} parts", parts.len());
        assert!(parts.len() <= PARTS_MAX);
        assert!(parts.iter().all(|p| p[2] > p[0] && p[3] > p[1]), "{rects:?}: an empty part");
        let (want, got) = (mask(rects), mask(&parts));
        for (w, g) in want.iter().zip(&got) {
            // Each pixel once (disjoint), exactly where the rectangles are.
            assert_eq!(*g, (*w > 0) as u8, "{rects:?} gave {parts:?}");
        }
    }

    #[test]
    fn bands_are_disjoint_bounded_and_exact() {
        // Nested, crossing, a comb (four teeth on one bar), a staircase, the
        // same rectangle four times, touching ones.
        check(&[[0, 0, 12, 12], [2, 2, 10, 10], [4, 4, 8, 8], [5, 5, 6, 6]]);
        check(&[[0, 4, 12, 8], [4, 0, 8, 12], [2, 2, 10, 10], [5, 1, 7, 11]]);
        check(&[[0, 0, 12, 2], [0, 2, 2, 12], [4, 2, 6, 12], [8, 2, 10, 12]]);
        check(&[[0, 0, 2, 8], [3, 1, 5, 9], [6, 2, 8, 10], [9, 3, 11, 11]]);
        check(&[[1, 1, 4, 4]; 4]);
        check(&[[0, 0, 4, 4], [4, 0, 8, 4], [0, 4, 4, 8], [4, 4, 8, 8]]);
        // The menu bar: the bar, and the pill's box under it.
        assert_eq!(bands(&[[0, 0, 12, 3], [4, 3, 8, 9]]), vec![[0, 0, 12, 3], [4, 3, 8, 9]]);
        let mut g = Lcg(573);
        for _ in 0..20000 {
            let n = 1 + g.next(RECTS_MAX as i64) as usize;
            let rects: Vec<[i64; 4]> = (0..n)
                .map(|_| {
                    let (x0, y0) = (g.next(GRID - 1), g.next(GRID - 1));
                    [x0, y0, x0 + 1 + g.next(GRID - x0), y0 + 1 + g.next(GRID - y0)]
                })
                .map(|r| [r[0], r[1], r[2].min(GRID), r[3].min(GRID)])
                .collect();
            check(&rects);
        }
        assert!(bands(&[]).is_empty());
    }

    #[test]
    fn the_worst_case_is_reached_and_not_passed() {
        // Four rectangles whose y edges are all different, each band holding
        // as many disjoint intervals as rectangles cross it.
        let rects = [[0, 0, 1, 7], [2, 1, 3, 6], [4, 2, 5, 5], [6, 3, 7, 4]];
        let parts = bands(&rects);
        assert_eq!(parts.len(), 1 + 2 + 3 + 4 + 3 + 2 + 1);
        assert!(parts.len() <= PARTS_MAX);
    }
}
