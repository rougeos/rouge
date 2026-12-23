//! A popup that has gone, seen for a moment more (T769): `rouge_popup_exit_v1`
//! (protocols/rouge-popup-exit-v1.xml) and the fade the compositor draws.
//!
//! - **Why here.** A popup holds the keyboard and the next press until it is destroyed, so a
//!   client cannot keep one for the time of a fade: the press after a menu closes would be lost.
//!   It destroys the popup at once, and what is still seen of it is a picture of ours. The picture
//!   is no surface: nothing finds it under the pointer, and no key goes to it.
//! - **Who.** A popup whose client asked for it on its surface (`asked`), and whose window is on
//!   the screen. What was asked last holds when the popup goes, since the compositor may dismiss
//!   one at any time (a press outside).
//! - **The picture** is made once, as the popup is destroyed (`Comp::popup_leaves`): its surfaces as
//!   last committed, its fill, and its material with the blur the last frame had, into a texture of
//!   our own (`keep_gles`, `keep_pixman`). So parts that overlap fade as one, and no buffer of the client's is held.
//! - **The motion** is the standard exit (D229, kit/design/motion.md): a spring with no bounce of
//!   `DURATION`, down to `SIZE` of the popup's size about its middle; with reduced motion, a fade
//!   in place. The numbers are the desktop's: a client names none.
//! - **Its place** is the popup's own from its window's surface, so it moves with the window. It
//!   is drawn over the popup it opened from while that one is open, else over the window and under
//!   the window's open popups (render.rs, `window_framed`).
//! - **Frames.** While one is leaving, each frame asks for the next (`Comp::after_frame`); the
//!   frame that finds it ended draws without it, and asks for none.
//! - **Bounds.** At most `PICTURES_MAX` pictures, together at most one output's pixels; a popup
//!   that would go past either goes at once. A picture is held for a quarter of a second at most,
//!   so the same bound is on the work of making them.

use std::{
    f64::consts::TAU,
    sync::atomic::{AtomicU32, Ordering},
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Bind, ContextId, ImportAll, ImportMem, Offscreen, Renderer, Texture,
            element::{
                Element, Id, Kind, RenderElement,
                surface::render_elements_from_surface_tree,
                texture::TextureRenderElement,
            },
            gles::{GlesRenderer, GlesTexture},
            pixman::{PixmanRenderer, PixmanTexture},
            utils::{CommitCounter, DamageSet, OpaqueRegions},
        },
    },
    desktop::{PopupKind, find_popup_root_surface, get_popup_toplevel_coords, utils::surface_primary_scanout_output},
    reexports::{
        pixman,
        wayland_server::{Client, DataInit, DisplayHandle, New, Resource, WEnum, backend::GlobalId, protocol::wl_surface::WlSurface},
    },
    utils::{Buffer as BufferCoords, IsAlive, Logical, Physical, Point, Rectangle, Scale, Size, Transform},
    wayland::{Dispatch2, GlobalDispatch2, compositor::with_states, shell::xdg::PopupSurface},
};

use crate::blur::{Cache, MaterialDraw, MaterialElement, draw_onto, merge, parts_px};
use crate::fill::{FillElement, Tint};
use crate::render::{OutElem, OutElems, RoundDraw, popup_from, popup_px, read_back};
use crate::state::{Comp, win_id};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;
    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-popup-exit-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/rouge-popup-exit-v1.xml");
}
use proto::rouge_popup_exit_manager_v1::{self as mgr, RougePopupExitManagerV1};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-popup-exit-v1.xml");

type Rect = Rectangle<i32, Physical>;

/// The standard exit's spring (`--motion-appear`'s second number, kit/design/theme.css):
/// its duration as a spring's is given, 2π over its frequency. It has no bounce.
const DURATION: f64 = 0.2;
/// The size it leaves to, of its own.
const SIZE: f64 = 0.96;
/// The fade with reduced motion: how long, eased at both ends (kit/design/motion.md, section 7).
const REDUCED: f64 = 0.18;
/// Less than this of its strength is less than one step of a screen's 255: it has ended.
const ENDED: f64 = 1.0 / 255.0;
/// The most pictures held at a time.
const PICTURES_MAX: usize = 16;

/// How a popup leaves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Exit {
    Standard,
    Fade,
}

/// How a leaving popup is drawn at a moment: its strength, and its size of its own.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Look {
    strength: f64,
    size: f64,
}

impl Exit {
    /// Its look `t` after the popup went.
    fn look(self, t: Duration) -> Look {
        let t = t.as_secs_f64();
        match self {
            Exit::Standard => {
                // What is left of the way: a critically damped spring from rest.
                let x = TAU / DURATION * t;
                let left = (1.0 + x) * (-x).exp();
                Look { strength: left, size: SIZE + (1.0 - SIZE) * left }
            }
            Exit::Fade => {
                let u = (t / REDUCED).min(1.0);
                Look { strength: 1.0 - u * u * (3.0 - 2.0 * u), size: 1.0 }
            }
        }
    }
}

/// What a surface's client last asked for its popup (0: nothing).
#[derive(Default)]
struct Asked(AtomicU32);

fn asked(surface: &WlSurface) -> Option<Exit> {
    match with_states(surface, |s| s.data_map.get::<Asked>().map_or(0, |a| a.0.load(Ordering::Relaxed))) {
        1 => Some(Exit::Standard),
        2 => Some(Exit::Fade),
        _ => None,
    }
}

/// A popup's picture, of the renderer that drew it.
pub enum Picture {
    Gles(GlesTexture),
    Pixman(PixmanTexture),
}

/// A popup as the last frame showed it, for its picture.
pub struct Last<'a> {
    pub surface: &'a WlSurface,
    /// Where its surface is, in the pass's pixels.
    pub at: Point<i32, Physical>,
    pub scale: f64,
    /// The pass's pixels.
    pub out: Size<i32, Physical>,
    pub tint: Tint,
    /// The most pixels its picture may have, and the largest side.
    pub room: u64,
    pub max_side: i32,
}

/// A popup that has gone and is still seen.
pub struct Gone {
    /// Its window's surface, and the surface it opened from (the window's or another popup's).
    pub root: WlSurface,
    parent: WlSurface,
    /// Its surface's place from its window's, in points.
    from: Point<i32, Logical>,
    /// The scale of its picture, and in the picture's pixels, from the popup's surface: where the
    /// picture is, and the middle it shrinks about.
    scale: f64,
    at: Rect,
    middle: (f64, f64),
    picture: Picture,
    exit: Exit,
    since: Instant,
    look: Look,
    id: Id,
    commit: CommitCounter,
}

impl Gone {
    /// Where it is drawn, in the pass's pixels: `base` its window's surface there.
    fn place(&self, base: Point<i32, Physical>, scale: f64) -> Rect {
        placed(self.at, self.middle, self.look.size, scale / self.scale, popup_px(base, self.from, scale))
    }

    fn pixels(&self) -> u64 {
        pixels(self.at)
    }
}

fn pixels(r: Rect) -> u64 {
    r.size.w.max(0) as u64 * r.size.h.max(0) as u64
}

/// `at` drawn `size` of itself about `middle` (both from the popup's surface, in its picture's
/// pixels), `by` the pass's pixels to one of the picture's, from the surface's pixel `o`. Each
/// edge is rounded alone, so at rest it is the picture's own pixels.
fn placed(at: Rect, middle: (f64, f64), size: f64, by: f64, o: Point<i32, Physical>) -> Rect {
    let edge = |o: i32, v: i64, m: f64| (f64::from(o) + (m + (v as f64 - m) * size) * by).round() as i32;
    let (x, y, w, h) = (i64::from(at.loc.x), i64::from(at.loc.y), i64::from(at.size.w), i64::from(at.size.h));
    let (x0, y0) = (edge(o.x, x, middle.0), edge(o.y, y, middle.1));
    let (x1, y1) = (edge(o.x, x + w, middle.0), edge(o.y, y + h, middle.1));
    Rectangle::new((x0, y0).into(), (x1.saturating_sub(x0).max(0), y1.saturating_sub(y0).max(0)).into())
}

/// The popups leaving, and the protocol's global.
pub struct Leaving {
    _global: GlobalId,
    /// In the order they went, so a submenu before its menu: the earlier is in front.
    pub gone: Vec<Gone>,
    /// The check's: each is drawn as it is this long after it went, and stays so.
    held: Option<Duration>,
    pub stats: Stats,
}

/// For the control socket's `leaving`: since start, the pictures made and the popups that asked
/// and went at once, with why the last did; and the last picture's making, in ms.
#[derive(Default, Clone, serde::Serialize)]
pub struct Stats {
    pub made: u64,
    pub at_once: u64,
    pub why: Option<String>,
    pub last_ms: f64,
}

impl Leaving {
    pub fn new(dh: &DisplayHandle) -> Leaving {
        Leaving { _global: dh.create_global::<Comp, RougePopupExitManagerV1, _>(1, ExitGlobal), gone: Vec::new(), held: None, stats: Stats::default() }
    }

    /// Whether the next frame differs from this one for a popup leaving.
    pub fn runs(&self) -> bool {
        !self.gone.is_empty() && self.held.is_none()
    }

    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "stats": self.stats,
            "pixels": self.gone.iter().map(Gone::pixels).sum::<u64>(),
            "leaving": self.gone.iter().map(|g| serde_json::json!({ "strength": g.look.strength, "size": g.look.size })).collect::<Vec<_>>(),
        })
    }
}

impl Comp {
    /// A popup is being destroyed: kept as a picture that leaves, when its client asked for it.
    pub fn popup_leaves(&mut self, popup: &PopupSurface) {
        let Some(exit) = asked(popup.wl_surface()) else { return };
        let t0 = Instant::now();
        match self.keep(popup, if self.reduced_motion { Exit::Fade } else { exit }) {
            Ok(gone) => {
                self.leaving.gone.push(gone);
                self.leaving.stats.made += 1;
                self.leaving.stats.last_ms = t0.elapsed().as_secs_f64() * 1000.0;
            }
            Err(why) => {
                tracing::debug!("a popup goes at once: {why}");
                self.leaving.stats.at_once += 1;
                self.leaving.stats.why = Some(why);
            }
        }
    }

    fn keep(&mut self, popup: &PopupSurface, exit: Exit) -> Result<Gone, String> {
        let surface = popup.wl_surface();
        if !self.backend.is_active() || with_states(surface, |s| surface_primary_scanout_output(surface, s)).is_none() {
            return Err("it was not on the screen".into());
        }
        if self.leaving.gone.len() >= PICTURES_MAX {
            return Err(format!("{PICTURES_MAX} are leaving"));
        }
        let kind = PopupKind::Xdg(popup.clone());
        let parent = popup.get_parent_surface().ok_or("it has no parent")?;
        let root = find_popup_root_surface(&kind).map_err(|_| "its window is gone")?;
        let window = self.space.elements().find(|w| w.toplevel().is_some_and(|t| *t.wl_surface() == root)).ok_or("its window is not on the screen")?;
        let loc = self.space.element_location(window).ok_or("its window has no place")?;
        // Its place as the last frame had it (render.rs, `content` and `window_framed`).
        let screen = self.output_rect();
        let scale = self.draw_scale();
        let offset = self.frame_draws.get(&win_id(window)).map(|f| f.offset).unwrap_or_default();
        let base: Point<i32, Physical> = (loc - crate::shape::geometry(window).loc + offset - screen.loc).to_physical_precise_round(scale);
        let own = popup.with_committed_state(|s| s.map(|s| s.geometry.loc).unwrap_or_default());
        let from = popup_from(window, &kind, get_popup_toplevel_coords(&kind) + own);
        let at = popup_px(base, from, scale);
        let out: Size<i32, Physical> = screen.size.to_physical_precise_round(scale);
        let held: u64 = self.leaving.gone.iter().map(Gone::pixels).sum();
        let room = pixels(Rectangle::from_size(out)).saturating_sub(held);
        let last = Last { surface, at, scale, out, tint: self.tint, room, max_side: self.max_texture };
        let (picture, place) = self.backend.keep_popup(&last)?;
        let place = Rectangle::new((place.loc.x.saturating_sub(at.x), place.loc.y.saturating_sub(at.y)).into(), place.size);
        // The middle of the popup's window geometry, so without the room of a shadow; kept inside
        // the picture, since the geometry is the client's to name.
        let geo = crate::shape::sane_rect(kind.geometry());
        let mid = |g: i32, gs: i32, p: i32, ps: i32| {
            let (p, end) = (f64::from(p), f64::from(p) + f64::from(ps));
            if geo.is_empty() { (p + end) / 2.0 } else { ((f64::from(g) + f64::from(gs) / 2.0) * scale).clamp(p, end) }
        };
        let middle = (mid(geo.loc.x, geo.size.w, place.loc.x, place.size.w), mid(geo.loc.y, geo.size.h, place.loc.y, place.size.h));
        let since = Instant::now();
        Ok(Gone { root, parent, from, scale, at: place, middle, picture, exit, since, look: exit.look(Duration::ZERO), id: Id::new(), commit: CommitCounter::default() })
    }

    /// Before each frame: each leaving popup as it is now, and those that have ended let go.
    pub fn leaving_prepare(&mut self) {
        let (now, held) = (Instant::now(), self.leaving.held);
        self.leaving.gone.retain_mut(|g| {
            let look = g.exit.look(held.unwrap_or_else(|| now.saturating_duration_since(g.since)));
            if look != g.look {
                g.look = look;
                g.commit.increment();
            }
            look.strength >= ENDED && g.root.alive()
        });
    }

    /// The check's: every fade held at `t`, or let run.
    pub fn hold_leaving(&mut self, t: Option<Duration>) {
        self.leaving.held = t;
        self.schedule_redraw();
    }
}

/// The popups leaving from the window of `root`, those that opened from a surface `here` accepts,
/// front to back. `base`: the window's surface, in the pass's pixels.
pub fn draw<R>(r: &mut R, out: &mut Vec<OutElem<R>>, gone: &[Gone], root: &WlSurface, base: Point<i32, Physical>, scale: f64, here: impl Fn(&WlSurface) -> bool)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    for g in gone.iter().filter(|g| g.root == *root && here(&g.parent)) {
        if let Some(tex) = R::kept(&g.picture) {
            out.push(OutElems::Leaving(LeavingElement::new(r.context_id(), tex.clone(), g, g.place(base, scale))));
        }
    }
}

/// A leaving popup in the scene: its picture, on the pixels it is given.
pub struct LeavingElement<T: Texture> {
    inner: TextureRenderElement<T>,
    geo: Rect,
    commit: CommitCounter,
}

impl<T: Texture> LeavingElement<T> {
    fn new(context: ContextId<T>, tex: T, g: &Gone, geo: Rect) -> LeavingElement<T> {
        let inner = TextureRenderElement::from_static_texture(
            g.id.clone(),
            context,
            (0.0, 0.0),
            tex,
            1,
            Transform::Normal,
            Some(g.look.strength as f32),
            None,
            None,
            None,
            Kind::Unspecified,
        );
        LeavingElement { inner, geo, commit: g.commit }
    }
}

impl<T: Texture> Element for LeavingElement<T> {
    fn id(&self) -> &Id {
        self.inner.id()
    }

    fn current_commit(&self) -> CommitCounter {
        self.commit
    }

    fn src(&self) -> Rectangle<f64, BufferCoords> {
        self.inner.src()
    }

    fn geometry(&self, _scale: Scale<f64>) -> Rect {
        self.geo
    }

    fn damage_since(&self, _scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        if commit == Some(self.commit) { DamageSet::from_slice(&[]) } else { DamageSet::from_slice(&[Rectangle::from_size(self.geo.size)]) }
    }

    fn opaque_regions(&self, _scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        OpaqueRegions::default()
    }

    fn kind(&self) -> Kind {
        Kind::Unspecified
    }
}

impl<R, T> RenderElement<R> for LeavingElement<T>
where
    R: Renderer<TextureId = T>,
    T: Texture,
{
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rect,
        damage: &[Rect],
        opaque_regions: &[Rect],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), R::Error> {
        RenderElement::<R>::draw(&self.inner, frame, src, dst, damage, opaque_regions, cache)
    }
}

/// What the last frame drew of a popup, front to back, and the box of it: its surfaces, its fill,
/// and its material with the blur it had.
fn parts<R>(r: &mut R, last: &Last<'_>, blur: &Cache<R::TextureId>) -> Result<(Vec<OutElem<R>>, Rect), String>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let mut out: Vec<OutElem<R>> =
        render_elements_from_surface_tree(r, last.surface, last.at, last.scale, 1.0, Kind::Unspecified).into_iter().map(OutElems::Surface).collect();
    let region = out.iter().map(|e| e.geometry(Scale::from(last.scale))).reduce(merge).filter(|r| !r.is_empty()).ok_or("it has no picture")?;
    if region.size.w > last.max_side || region.size.h > last.max_side || pixels(region) > last.room {
        return Err(format!("its picture of {} by {} pixels is past the bounds", region.size.w, region.size.h));
    }
    let rects = parts_px(last.surface, last.at, last.scale);
    out.extend(FillElement::new(last.surface, rects.clone(), None, last.tint).map(OutElems::Fill));
    if let Some(mut m) = MaterialElement::new(last.surface, rects, None)
        && blur.as_drawn(&mut m, last.scale, last.out)
    {
        out.push(OutElems::Material(m));
    }
    Ok((out, region))
}

/// Nothing: what a popup's picture has where the popup draws nothing.
const CLEAR: [f32; 4] = [0.0; 4];

/// The picture of a popup as the last frame drew it, and its place in the pass's pixels.
pub fn keep_gles(r: &mut GlesRenderer, last: &Last<'_>, blur: &Cache<GlesTexture>) -> Result<(Picture, Rect), String> {
    let (mut elems, region) = parts(r, last, blur)?;
    let cuts = crate::blur::programs(r);
    crate::fill::prepass_gles(r, &mut elems, last.scale, last.out, &mut Default::default(), cuts);
    let mut tex = Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Abgr8888, (region.size.w, region.size.h).into()).map_err(|e| e.to_string())?;
    {
        let mut target = r.bind(&mut tex).map_err(|e| e.to_string())?;
        draw_onto(r, &mut target, &elems, region, last.scale, CLEAR)?;
    }
    Ok((Picture::Gles(tex), region))
}

/// `keep_gles` for pixman.
pub fn keep_pixman(r: &mut PixmanRenderer, last: &Last<'_>, blur: &Cache<PixmanTexture>) -> Result<(Picture, Rect), String> {
    let (mut elems, region) = parts(r, last, blur)?;
    crate::fill::prepass_pixman(r, &mut elems, last.scale, last.out, &mut Default::default());
    let size: Size<i32, BufferCoords> = (region.size.w, region.size.h).into();
    let mut image = Offscreen::<pixman::Image<'static, 'static>>::create_buffer(r, Fourcc::Abgr8888, size).map_err(|e| format!("{e:?}"))?;
    let px = {
        let mut target = r.bind(&mut image).map_err(|e| format!("{e:?}"))?;
        draw_onto::<PixmanRenderer>(r, &mut target, &elems, region, last.scale, CLEAR)?;
        read_back(r, &target, region.size)?
    };
    let tex = r.import_memory(&px, Fourcc::Abgr8888, size, false).map_err(|e| format!("{e:?}"))?;
    Ok((Picture::Pixman(tex), region))
}

pub struct ExitGlobal;
pub struct ExitManager;

impl GlobalDispatch2<RougePopupExitManagerV1, Comp> for ExitGlobal {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<RougePopupExitManagerV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, ExitManager);
    }
}

impl Dispatch2<RougePopupExitManagerV1, Comp> for ExitManager {
    fn request(&self, _: &mut Comp, _: &Client, res: &RougePopupExitManagerV1, req: mgr::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        match req {
            mgr::Request::Destroy => {}
            mgr::Request::SetExit { surface, exit } => match exit {
                WEnum::Value(exit) => with_states(&surface, |s| {
                    s.data_map.get_or_insert_threadsafe(Asked::default).0.store(exit as u32, Ordering::Relaxed);
                }),
                WEnum::Unknown(n) => {
                    tracing::warn!("popup exit: protocol error bad_exit: {n}");
                    res.post_error(mgr::Error::BadExit as u32, format!("no exit is numbered {n}"));
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_fades_and_ends_in_a_quarter_of_a_second() {
        for (exit, least) in [(Exit::Standard, 0.96), (Exit::Fade, 1.0)] {
            assert_eq!(exit.look(Duration::ZERO), Look { strength: 1.0, size: 1.0 });
            let looks: Vec<Look> = (0..=250).map(|ms| exit.look(Duration::from_millis(ms))).collect();
            assert!(looks.windows(2).all(|w| w[1].strength <= w[0].strength && w[1].size <= w[0].size), "{exit:?} turns back");
            assert!(looks.iter().all(|l| l.size >= least));
            assert!(looks[250].strength < ENDED, "{exit:?} has not ended: {:?}", looks[250]);
        }
        // The renderer's spring of the same numbers: half way in 53 ms, nine tenths in 124.
        assert!((Exit::Standard.look(Duration::from_millis(53)).strength - 0.5).abs() < 0.01);
        assert!((Exit::Standard.look(Duration::from_millis(124)).strength - 0.1).abs() < 0.01);
    }

    #[test]
    fn it_leaves_from_its_own_pixels_about_its_middle() {
        let at = Rect::new((-24, -24).into(), (248, 148).into());
        let middle = (100.0, 50.0);
        assert_eq!(placed(at, middle, 1.0, 1.0, (300, 200).into()), Rect::new((276, 176).into(), (248, 148).into()));
        let small = placed(at, middle, 0.96, 1.0, (300, 200).into());
        assert_eq!(small, Rect::new((281, 179).into(), (238, 142).into()));
        // Drawn at another scale than its picture's: as large as it was, in points.
        assert_eq!(placed(at, middle, 1.0, 2.0, (600, 400).into()), Rect::new((552, 352).into(), (496, 296).into()));
        // Far from anything: no overflow.
        placed(Rect::new((i32::MIN, i32::MAX).into(), (i32::MAX, i32::MAX).into()), (0.0, 0.0), 1.0, 1e9, (i32::MAX, i32::MIN).into());
    }
}
