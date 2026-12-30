//! A minimized window's small picture in the dock (T2393; the protocol in
//! protocols/rouge-window-pictures-v1.xml).
//!
//! - **The picture** is made once, as the window is minimized (minimize.rs), of the one that its fade
//!   has (leaving.rs): the window's body without its shadow, halved until it fits. So it is what the
//!   window last showed. A window whose fade has none has none here, and the dock shows its app's icon.
//! - **Bounds.** The longer side is `TILE` points at its screen's scale, `SIDE_MAX` pixels at most, and
//!   `PLACES_MAX` windows have one: 5.3 MB in all.
//! - **It is private.** It is in our memory or the graphics card's and nowhere else: in no file, no log
//!   and no answer. The dock is told its size (dock.rs) and says where it belongs; it never gets it.
//! - **How long.** While the window is minimized. Once it is back or closed, until the dock's surface
//!   names it no more, so that its place is not empty before the dock has closed it; `LINGERS` at most.
//! - **Where.** On the dock's own surface alone (`pictures_look`), over its pixels: the dock paints its
//!   bar's background itself while the bar grows, and a picture under that would be seen through it.
//!   What the dock has in front of a picture, as an app's icon at its corner, is a part of the place that
//!   it names: its pixels are drawn there once more, with round corners, or that background would show
//!   round the icon. How faded a picture is while it is pressed it says too: what the dock fades of its own
//!   pixels does not fade the picture. Its popups are in front of all, and on the locked screen there is no dock.

use std::{
    collections::{HashMap, HashSet},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Bind, Frame as _, ImportAll, ImportMem, Offscreen, Renderer, Texture, TextureFilter,
            element::{Element, Id, Kind, surface::render_elements_from_surface_tree, utils::CropRenderElement},
            gles::{GlesRenderer, GlesTexture},
            pixman::{PixmanRenderer, PixmanTexture},
            utils::CommitCounter,
        },
    },
    desktop::{LayerSurface, Window, layer_map_for_output},
    reexports::{
        calloop::timer::{TimeoutAction, Timer},
        wayland_server::{
            Client, DataInit, DisplayHandle, New, Resource, Weak,
            backend::{ClientId, GlobalId},
            protocol::wl_surface::WlSurface,
        },
    },
    utils::{Buffer as BufferCoords, IsAlive, Logical, Physical, Point, Rectangle, Size, Transform},
    wayland::{
        Dispatch2, GlobalDispatch2,
        compositor::{Cacheable, with_states},
    },
};

use crate::{
    app_scale::AppSurface,
    blur::MaterialDraw,
    damage::{App, Counted},
    leaving::{CLEAR, LeavingElement, Picture, Rect, image_of},
    render::{OutElem, OutElems, RoundClip, RoundDraw, Rounded},
    screens::ScreenId,
    state::{Comp, win_id},
    to_dock::Ways,
};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;
    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-window-pictures-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/rouge-window-pictures-v1.xml");
}
use proto::{
    rouge_window_pictures_manager_v1::{self as mgr, RougeWindowPicturesManagerV1},
    rouge_window_pictures_v1::{self as pics, RougeWindowPicturesV1},
};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-window-pictures-v1.xml");

/// The dock's largest tile, in points.
const TILE: f64 = 48.0;
/// The longest side of a picture, in pixels.
const SIDE_MAX: i32 = 144;
/// The most places a surface may name, and pictures held: as many windows as the dock is told of.
const PLACES_MAX: usize = 64;
/// The longest side of a place, in points.
const PLACE_MAX: f64 = 64.0;
const RADIUS_MAX: f64 = 32.0;
/// The range that a coordinate is brought into, in points.
const SANE: i32 = 65536;
/// A point is so many of the units that a place is told in.
const UNITS: i32 = 256;
/// How long the picture of a window that is back is kept for a dock that still names it.
const LINGERS: Duration = Duration::from_secs(1);

type Points = Rectangle<f64, Logical>;

/// One place, as it was named.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Place {
    window: u64,
    at: Points,
    radius: f64,
    /// Where the surface's own pixels stay in front, from the place's corner, and the radius of its corners. It is
    /// drawn within the place alone.
    front: Option<(Points, f64)>,
    /// How much of the picture is taken away: 0 draws it whole.
    fade: f64,
}

/// A surface's places, double-buffered.
#[derive(Clone, Default, Debug)]
struct Places(Vec<Place>);

impl Cacheable for Places {
    fn commit(&mut self, _dh: &DisplayHandle) -> Self {
        self.clone()
    }

    fn merge_into(self, into: &mut Self, _dh: &DisplayHandle) {
        *into = self;
    }
}

fn places_of(surface: &WlSurface) -> Vec<Place> {
    with_states(surface, |s| s.cached_state.get::<Places>().current().0.clone())
}

/// The places of a `set_places` array, those that can be drawn; none where it is not one.
fn parse(places: &[u8]) -> Option<Vec<Place>> {
    const REC: usize = 13 * 4;
    if !places.len().is_multiple_of(REC) || places.len() / REC > PLACES_MAX {
        return None;
    }
    let points = |v: i32| f64::from(v.clamp(-SANE * UNITS, SANE * UNITS)) / f64::from(UNITS);
    let rect = |v: &[i32]| -> Points { Rectangle::new((points(v[0]), points(v[1])).into(), (points(v[2]).max(0.0), points(v[3]).max(0.0)).into()) };
    let mut seen = HashSet::new();
    let all = places.as_chunks::<REC>().0.iter().map(|rec| {
        let v: Vec<i32> = rec.as_chunks::<4>().0.iter().map(|b| i32::from_ne_bytes(*b)).collect();
        let at = rect(&v[2..6]);
        Place {
            window: (u64::from(v[0] as u32) << 32) | u64::from(v[1] as u32),
            at,
            radius: points(v[6]).clamp(0.0, RADIUS_MAX),
            front: Some(rect(&v[7..11])).filter(|r| r.intersection(Rectangle::from_size(at.size)).is_some_and(|r| !r.is_empty())).map(|r| (r, points(v[11]).clamp(0.0, RADIUS_MAX))),
            fade: points(v[12]).clamp(0.0, 1.0),
        }
    });
    Some(all.filter(|p| !p.at.is_empty() && p.at.size.w <= PLACE_MAX && p.at.size.h <= PLACE_MAX && seen.insert(p.window)).collect())
}

/// The size of a picture of `of` pixels whose longer side is `side` at most: never larger than it is.
fn fitted(of: Size<i32, Physical>, side: i32) -> Size<i32, Physical> {
    let by = f64::from(side) / f64::from(of.w.max(of.h));
    let fit = |v: i32| ((f64::from(v) * by).round() as i32).max(1);
    if by >= 1.0 { of } else { (fit(of.w), fit(of.h)).into() }
}

/// The sizes on the way from `of` to `to`: halves, so that each pixel of one is made of all those of the
/// one before that it covers, and the last less than a half.
fn halves(of: Size<i32, Physical>, to: Size<i32, Physical>) -> Vec<Size<i32, Physical>> {
    let mut all = Vec::new();
    let mut now = of;
    while now.w / 2 >= to.w && now.h / 2 >= to.h {
        now = (now.w / 2, now.h / 2).into();
        all.push(now);
    }
    if now != to || all.is_empty() {
        all.push(to);
    }
    all
}

/// `part` of a picture drawn over the whole of `target`, which is `size` large.
fn draw_part<R: Renderer>(r: &mut R, target: &mut R::Framebuffer<'_>, from: &R::TextureId, part: Rectangle<f64, BufferCoords>, size: Size<i32, Physical>) -> Result<(), String> {
    // (Each pass sets its own again. pixman has the one filter, and shrinks by it too.)
    r.upscale_filter(TextureFilter::Linear).and_then(|_| r.downscale_filter(TextureFilter::Linear)).map_err(|e| format!("{e:?}"))?;
    let whole = Rectangle::from_size(size);
    let mut frame = r.render(target, size, Transform::Normal).map_err(|e| format!("{e:?}"))?;
    frame.clear(CLEAR.into(), &[whole]).map_err(|e| format!("{e:?}"))?;
    frame.render_texture_from_to(from, part, whole, &[whole], &[], Transform::Normal, 1.0).map_err(|e| format!("{e:?}"))?;
    frame.finish().map(|_| ()).map_err(|e| format!("{e:?}"))
}

fn whole_of(size: Size<i32, Physical>) -> Rectangle<f64, BufferCoords> {
    Rectangle::from_size((f64::from(size.w), f64::from(size.h)).into())
}

/// A picture half as large; none of one that is as small as a picture in the dock already.
pub fn half_gles(r: &mut GlesRenderer, from: &GlesTexture) -> Option<GlesTexture> {
    let (size, half) = half_of(from.width(), from.height())?;
    match shrink_gles(r, from, whole_of(size), half) {
        Ok(Picture::Gles(tex)) => Some(tex),
        _ => None,
    }
}

/// `half_gles` for pixman.
pub fn half_pixman(r: &mut PixmanRenderer, from: &PixmanTexture) -> Option<PixmanTexture> {
    let (size, half) = half_of(from.width(), from.height())?;
    match shrink_pixman(r, from, whole_of(size), half) {
        Ok(Picture::Pixman(tex)) => Some(tex),
        _ => None,
    }
}

/// The size of a picture, and the longer side of one half as large.
fn half_of(w: u32, h: u32) -> Option<(Size<i32, Physical>, i32)> {
    let half = w.max(h) as i32 / 2;
    (half > TILE as i32 / 2).then_some(((w as i32, h as i32).into(), half))
}

/// `part` of a picture, its longer side `side` at most.
pub fn shrink_gles(r: &mut GlesRenderer, from: &GlesTexture, part: Rectangle<f64, BufferCoords>, side: i32) -> Result<Picture, String> {
    let (mut now, mut part, size) = (from.clone(), part, size_of(part));
    for size in halves(size, fitted(size, side)) {
        let mut tex = Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Abgr8888, (size.w, size.h).into()).map_err(|e| e.to_string())?;
        {
            let mut target = r.bind(&mut tex).map_err(|e| e.to_string())?;
            draw_part(r, &mut target, &now, part, size)?;
        }
        (now, part) = (tex, whole_of(size));
    }
    Ok(Picture::Gles(now))
}

/// `shrink_gles` for pixman.
pub fn shrink_pixman(r: &mut PixmanRenderer, from: &PixmanTexture, part: Rectangle<f64, BufferCoords>, side: i32) -> Result<Picture, String> {
    let (mut now, mut part, size) = (from.clone(), part, size_of(part));
    for size in halves(size, fitted(size, side)) {
        let mut image = image_of(r, size)?;
        {
            let mut target = r.bind(&mut image).map_err(|e| format!("{e:?}"))?;
            draw_part(r, &mut target, &now, part, size)?;
        }
        (now, part) = (PixmanTexture::from(image), whole_of(size));
    }
    Ok(Picture::Pixman(now))
}

fn size_of(part: Rectangle<f64, BufferCoords>) -> Size<i32, Physical> {
    ((part.size.w.round() as i32).max(1), (part.size.h.round() as i32).max(1)).into()
}

struct Small {
    picture: Picture,
    id: Id,
    commit: CommitCounter,
    /// How much of it the dock had taken away at its last commit.
    fade: f64,
    /// The window is back, or closed, since then.
    ends: Option<Instant>,
}

pub struct WindowPictures {
    _global: GlobalId,
    /// By the window's number.
    held: HashMap<u64, Small>,
    /// The dock's surface.
    dock: Option<LayerSurface>,
    /// One pixel, for those that are dark.
    /// How long the last one took to make.
    last_us: u128,
}

impl WindowPictures {
    pub fn new(dh: &DisplayHandle) -> WindowPictures {
        WindowPictures { _global: dh.create_global::<Comp, RougeWindowPicturesManagerV1, _>(1, PicturesGlobal), held: HashMap::new(), dock: None, last_us: 0 }
    }

    /// The size in pixels of the picture of a minimized window.
    pub fn size_of(&self, window: u64) -> Option<(u32, u32)> {
        self.held.get(&window).filter(|s| s.ends.is_none()).map(|s| s.picture.size())
    }

    fn bytes(&self) -> u64 {
        self.held.values().map(|s| s.picture.pixels() * 4).sum()
    }

    pub fn is_dock(&self, surface: &WlSurface) -> bool {
        self.dock.as_ref().is_some_and(|l| l.wl_surface() == surface)
    }

    pub fn report(&self) -> serde_json::Value {
        let sizes: serde_json::Map<_, _> = self.held.iter().map(|(w, s)| (w.to_string(), serde_json::json!(s.picture.size()))).collect();
        serde_json::json!({ "bytes": self.bytes(), "last_us": self.last_us as u64, "sizes": sizes })
    }

    /// A picture whose fade is another is drawn again: nothing else of it changes.
    fn refade(&mut self) {
        let Some(dock) = self.dock.as_ref().filter(|l| l.alive()) else { return };
        for place in places_of(dock.wl_surface()) {
            if let Some(small) = self.held.get_mut(&place.window)
                && small.fade != place.fade
            {
                small.fade = place.fade;
                small.commit.increment();
            }
        }
    }

    /// Those of windows that are back go, but for what the dock still names, until its time is over.
    fn tidy(&mut self) {
        if self.held.values().all(|s| s.ends.is_none()) {
            return;
        }
        let named: HashSet<u64> = self.dock.iter().filter(|l| l.alive()).flat_map(|l| places_of(l.wl_surface())).map(|p| p.window).collect();
        let now = Instant::now();
        self.held.retain(|w, s| s.ends.is_none_or(|t| now < t + LINGERS && named.contains(w)));
    }

    /// What is over the pixels of `surface`, front to back, whose corner is at `at` in the pass's pixels.
    /// Nothing for one that is not the dock. Of a window that is on its way only the second: what goes over
    /// the window too, near the end of the way there (to_dock.rs).
    pub fn elements<R>(&self, r: &mut R, ways: &Ways, surface: &WlSurface, size: Size<i32, Logical>, at: Point<i32, Physical>, scale: f64) -> (Vec<OutElem<R>>, Vec<OutElem<R>>)
    where
        R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
        R::TextureId: Clone + Texture + Send + 'static,
    {
        let (mut out, mut over_way) = (Vec::new(), Vec::new());
        if self.dock.as_ref().is_none_or(|l| l.wl_surface() != surface) {
            return (out, over_way);
        }
        let px = |r: Points| -> Rect {
            let edge = |v: f64| (v * scale).round() as i32;
            let (x0, y0, x1, y1) = (edge(r.loc.x), edge(r.loc.y), edge(r.loc.x + r.size.w), edge(r.loc.y + r.size.h));
            Rectangle::new((at.x.saturating_add(x0), at.y.saturating_add(y0)).into(), (x1 - x0, y1 - y0).into())
        };
        let (mut fronts, mut coming) = (Vec::new(), Vec::new());
        // What the surface has in front of a place: its whole, and its corners.
        let front_of = |place: &Place| place.front.map(|(f, radius)| {
            let whole = px(Rectangle::new(place.at.loc + f.loc, f.size));
            (whole, RoundClip { rect: whole, radius: radius * scale, corners: [true; 4], dim: 0.0 })
        });
        for place in places_of(surface) {
            if ways.has(place.window) {
                // (Past the place too: over the window all of it is wanted.)
                coming.extend(ways.front_strength(place.window).and_then(|s| Some((front_of(&place)?, s as f32))));
                continue;
            }
            let Some(small) = self.held.get(&place.window) else { continue };
            if !Rectangle::from_size(size.to_f64()).contains_rect(place.at) {
                continue;
            }
            let Some(tex) = R::kept(&small.picture) else { continue };
            let rect = px(place.at);
            let picture = LeavingElement::new(r.context_id(), tex.clone(), small.id.clone(), small.commit, 1.0 - place.fade, rect);
            let clip = RoundClip { rect, radius: place.radius * scale, corners: [true; 4], dim: 0.0 };
            out.push(OutElems::WindowPicture(Rounded::new(picture, clip)));
            fronts.extend(front_of(&place).and_then(|(whole, clip)| Some((whole.intersection(rect)?, clip))));
        }
        let app = App::of(surface);
        let front = |r: &mut R, cut: Rect, clip: RoundClip, strength: f32| -> Vec<OutElem<R>> {
            let own: Vec<AppSurface<R>> = render_elements_from_surface_tree(r, surface, at, scale, strength, Kind::Unspecified);
            own.into_iter().filter_map(|e| CropRenderElement::from_element(e, scale, cut)).map(|e| OutElems::Rounded(Counted::new(app, Rounded::new(e, clip)))).collect()
        };
        let before: Vec<OutElem<R>> = fronts.into_iter().flat_map(|(cut, clip)| front(r, cut, clip, 1.0)).collect();
        out.splice(0..0, before);
        over_way.extend(coming.into_iter().flat_map(|((cut, clip), strength)| front(r, cut, clip, strength)));
        (out, over_way)
    }
}

/// Where the pixels of `surface` itself begin among the elements of it and its popups.
pub fn own_from<E: Element>(elems: &[E], surface: &WlSurface) -> usize {
    let mut own = HashSet::new();
    smithay::wayland::compositor::with_surface_tree_downward(
        surface,
        (),
        |_, _, _| smithay::wayland::compositor::TraversalAction::DoChildren(()),
        |s, _, _| {
            own.insert(Id::from_wayland_resource(s));
        },
        |_, _, _| true,
    );
    elems.iter().position(|e| own.contains(e.id())).unwrap_or(elems.len())
}

impl Comp {
    /// The window has just been minimized, and its fade begun: its small picture, of the fade's.
    pub fn picture_window(&mut self, w: &Window) {
        let (id, t0) = (win_id(w), Instant::now());
        self.window_pictures.held.remove(&id);
        self.window_pictures.tidy();
        if self.window_pictures.held.len() >= PLACES_MAX {
            return;
        }
        let size = self.frame_rect(w).map_or_else(|| crate::shape::geometry(w).size, |r| r.size);
        let Some((from, part, scale)) = w.toplevel().and_then(|t| self.leaving.body_of(t.wl_surface(), size)) else {
            tracing::debug!("window {id}: it has no picture in the dock: its fade has none");
            return;
        };
        match self.backend.small_picture(from, part, ((TILE * scale).ceil() as i32).min(SIDE_MAX)) {
            Ok(picture) => {
                self.window_pictures.held.insert(id, Small { picture, id: Id::new(), commit: CommitCounter::default(), fade: 0.0, ends: None });
                self.window_pictures.last_us = t0.elapsed().as_micros();
            }
            Err(why) => tracing::warn!("window {id}: it has no picture in the dock: {why}"),
        }
    }

    /// The window is minimized no more: back, or closed.
    pub fn picture_ends(&mut self, w: &Window) {
        let Some(small) = self.window_pictures.held.get_mut(&win_id(w)) else { return };
        small.ends = Some(Instant::now());
        let later = Timer::from_duration(LINGERS);
        let set = self.handle.insert_source(later, |_, _, state| {
            state.window_pictures.tidy();
            state.schedule_redraw();
            TimeoutAction::Drop
        });
        if set.is_err() {
            self.window_pictures.held.remove(&win_id(w));
        }
    }

    /// The dock's surface, its screen, and its corner there now.
    fn dock_corner(&self) -> Option<(&WlSurface, ScreenId, Point<f64, Logical>)> {
        let l = self.window_pictures.dock.as_ref()?;
        let screen = self.surface_screen(l.wl_surface());
        let place = layer_map_for_output(&self.screens[screen].output).layer_geometry(l)?;
        Some((l.wl_surface(), screen, place.loc.to_f64() + Point::from((0.0, self.hiding.below(l.wl_surface())))))
    }

    /// Where the dock says that the picture of a window belongs: the screen, and in points from its corner.
    pub fn dock_slot(&self, window: u64) -> Option<(ScreenId, Points)> {
        let (surface, screen, corner) = self.dock_corner()?;
        let place = places_of(surface).into_iter().find(|p| p.window == window)?;
        Some((screen, Rectangle::new(corner + place.at.loc, place.at.size)))
    }

    /// About where the dock will have the next one: at the end of its bar.
    pub fn dock_end(&self) -> Option<(ScreenId, Points)> {
        let (surface, screen, corner) = self.dock_corner()?;
        let bar = crate::material::rects_of(surface)?.first().map(|p| [p.x0, p.y0, p.x1, p.y1].map(|v| v as f64))?;
        let [_, y0, x1, y1] = bar;
        let room = (y1 - y0) / 6.0;
        Some((screen, Rectangle::new(corner + Point::from((x1 - 5.0 * room, y0 + room)), (4.0 * room, 4.0 * room).into())))
    }

    /// The layer surfaces are others: which is the dock's. From `layers_changed`.
    pub fn pictures_look(&mut self) {
        self.window_pictures.dock = self.dock_surface();
        self.window_pictures.tidy();
    }

    /// `surface` has committed.
    pub fn pictures_commit(&mut self, surface: &WlSurface) {
        if self.window_pictures.dock.as_ref().is_some_and(|l| l.wl_surface() == surface) {
            self.window_pictures.refade();
            self.window_pictures.tidy();
        }
    }
}

pub struct PicturesGlobal;
pub struct PicturesManager;
/// An object's surface (weak: the object is inert once it goes).
pub struct PicturesObject(Option<Weak<WlSurface>>);

/// Whether a surface has an object (one at a time).
#[derive(Default)]
struct HasObject(AtomicBool);

impl GlobalDispatch2<RougeWindowPicturesManagerV1, Comp> for PicturesGlobal {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<RougeWindowPicturesManagerV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, PicturesManager);
    }
}

impl Dispatch2<RougeWindowPicturesManagerV1, Comp> for PicturesManager {
    fn request(&self, _: &mut Comp, _: &Client, res: &RougeWindowPicturesManagerV1, req: mgr::Request, _: &DisplayHandle, init: &mut DataInit<'_, Comp>) {
        match req {
            mgr::Request::Destroy => {}
            mgr::Request::GetWindowPictures { id, surface } => {
                let is_taken = with_states(&surface, |s| s.data_map.get_or_insert_threadsafe(HasObject::default).0.swap(true, Ordering::Relaxed));
                init.init(id, PicturesObject((!is_taken).then(|| surface.downgrade())));
                if is_taken {
                    res.post_error(mgr::Error::AlreadyHas as u32, "the surface already has the places of pictures".to_string());
                }
            }
        }
    }
}

impl Dispatch2<RougeWindowPicturesV1, Comp> for PicturesObject {
    fn request(&self, _: &mut Comp, _: &Client, res: &RougeWindowPicturesV1, req: pics::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        match req {
            // A destructor: `destroyed` follows at once.
            pics::Request::Destroy => {}
            pics::Request::SetPlaces { places } => {
                let Some(surface) = self.0.as_ref().and_then(|w| w.upgrade().ok()) else {
                    return res.post_error(pics::Error::Gone as u32, "the surface is gone".to_string());
                };
                match parse(&places) {
                    Some(places) => with_states(&surface, |s| s.cached_state.get::<Places>().pending().0 = places),
                    None => res.post_error(pics::Error::TooMany as u32, "an array that is not whole places, or more than 64".to_string()),
                }
            }
        }
    }

    fn destroyed(&self, _: &mut Comp, _: ClientId, _: &RougeWindowPicturesV1) {
        if let Some(surface) = self.0.as_ref().and_then(|w| w.upgrade().ok()) {
            with_states(&surface, |s| {
                if let Some(has) = s.data_map.get::<HasObject>() {
                    has.0.store(false, Ordering::Relaxed);
                }
                *s.cached_state.get::<Places>().pending() = Places::default();
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(v: &[i32]) -> Vec<u8> {
        v.iter().flat_map(|x| x.to_ne_bytes()).collect()
    }

    #[test]
    fn places_are_bounded_where_they_enter() {
        let units = |v: [i32; 13]| -> Vec<i32> { v.iter().enumerate().map(|(i, v)| if i < 2 { *v } else { v * UNITS }).collect() };
        let one = units([0, 7, 10, 20, 48, 32, 3, 30, 15, 40, 40, 99, 0]);
        let p = parse(&bytes(&one)).unwrap();
        assert_eq!((p.len(), p[0].window, p[0].at), (1, 7, Rectangle::new((10.0, 20.0).into(), (48.0, 32.0).into())));
        // The part in front, with its corners. One beside the place, or with no area, is none.
        assert_eq!(p[0].front, Some((Rectangle::new((30.0, 15.0).into(), (40.0, 40.0).into()), RADIUS_MAX)));
        for beside in [[48, 0, 5, 5], [-5, 0, 5, 5], [5, 5, 0, 5]] {
            let [x, y, w, h] = beside;
            assert_eq!(parse(&bytes(&units([0, 7, 10, 20, 48, 32, 3, x, y, w, h, 2, 0]))).unwrap()[0].front, None, "{beside:?}");
        }
        // The number's two halves.
        assert_eq!(parse(&bytes(&[1, -1, 0, 0, 1, 1, 99, 0, 0, 0, 0, 0, 0])).unwrap()[0].window, 0x1_ffff_ffff);
        assert_eq!(parse(&bytes(&[1, -1, 0, 0, 1, 1, i32::MAX, 0, 0, 0, 0, 0, 0])).unwrap()[0].radius, RADIUS_MAX);
        for (told, fade) in [(0, 0.0), (64, 0.25), (i32::MAX, 1.0), (-1, 0.0)] {
            assert_eq!(parse(&bytes(&[1, -1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, told])).unwrap()[0].fade, fade);
        }
        // Between two points.
        assert_eq!(parse(&bytes(&[0, 7, 128, -64, 12160, 256, 0, 0, 0, 0, 0, 0, 0])).unwrap()[0].at, Rectangle::new((0.5, -0.25).into(), (47.5, 1.0).into()));
        // Not whole, and too many.
        assert_eq!(parse(&bytes(&one[..12])), None);
        assert_eq!(parse(&bytes(&one.repeat(PLACES_MAX + 1))), None);
        // A second place of a window, one with no area, and one that is too large.
        assert_eq!(parse(&bytes(&one.repeat(2))).unwrap().len(), 1);
        for (w, h) in [(0, 5), (5, -5), (64 * UNITS + 1, 5), (5, i32::MAX)] {
            assert_eq!(parse(&bytes(&[0, 7, i32::MIN, i32::MAX, w, h, 0, i32::MIN, i32::MAX, i32::MAX, i32::MAX, i32::MAX, 0])), Some(Vec::new()), "{w} by {h}");
        }
    }

    #[test]
    fn a_picture_fits_and_is_never_enlarged() {
        assert_eq!(fitted((2400, 1600).into(), 96), (96, 64).into());
        assert_eq!(fitted((1000, 4000).into(), 96), (24, 96).into());
        assert_eq!(fitted((4000, 3).into(), 96), (96, 1).into());
        assert_eq!(fitted((40, 30).into(), 96), (40, 30).into());
    }

    #[test]
    fn it_is_halved_until_less_than_a_half_is_left() {
        let sizes = |of: (i32, i32), to: (i32, i32)| halves(of.into(), to.into()).into_iter().map(|s| (s.w, s.h)).collect::<Vec<_>>();
        assert_eq!(sizes((800, 400), (100, 50)), [(400, 200), (200, 100), (100, 50)]);
        assert_eq!(sizes((700, 401), (100, 57)), [(350, 200), (175, 100), (100, 57)]);
        assert_eq!(sizes((40, 30), (40, 30)), [(40, 30)]);
    }
}
