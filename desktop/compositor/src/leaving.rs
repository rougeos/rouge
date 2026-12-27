//! A popup that has gone, seen for a moment more (T769): `rouge_popup_exit_v1`
//! (protocols/rouge-popup-exit-v1.xml) and the fade the compositor draws.
//!
//! - **Why here.** A popup holds the keyboard and the next press until it is destroyed, so a
//!   client cannot keep one for the time of a fade: the press after a menu closes would be lost.
//!   It destroys the popup at once, and what is still seen of it is a picture of ours. The picture
//!   is no surface: nothing finds it under the pointer, and no key goes to it.
//! - **Who.** A popup of a window that the last frame showed (`Comp::popups_shown`), and whose
//!   client asked for it on its surface (`asked`). What was asked last holds when it goes, since the
//!   compositor may dismiss one at any time.
//! - **When.** As it is destroyed (`popup_leaves`); or, dismissed by a press outside, before the
//!   next frame (`popups_dismissed`), its client having yet to destroy it.
//! - **The picture** is made once, then: its surfaces as last committed, and its fill and material
//!   as the last frame drew them, with the blur it had, into a texture of our own (`keep_gles`,
//!   `keep_pixman`). So parts that overlap fade as one, and no buffer of the client's is held.
//!   Content committed after that frame shows with the material of that frame: a part that grew in
//!   that very moment has none for the fade.
//! - **The motion** is the standard exit (D229, kit/design/motion.md): a spring with no bounce of
//!   `DURATION`, down to `SIZE` of the popup's size about its middle; with reduced motion, a fade
//!   in place. The numbers are the desktop's: a client names none.
//! - **Its place** is the popup's own from its window's surface, so it moves with the window. It
//!   is drawn over the popup it opened from while that one is open, else over the window and under
//!   the window's open popups (render.rs, `window_framed`; `hand_on` for the order).
//! - **Frames.** While one is leaving, each frame asks for the next (`Comp::after_frame`); the
//!   frame that finds it ended draws without it, and asks for none.
//! - **Bounds.** In any quarter of a second, at most 16 pictures are made, together of at most one
//!   output's pixels (`Spent`); a popup that would go past either goes at once. The window with the
//!   keyboard has three quarters of both, all the others together the last: no window behind takes
//!   the front one's, nor learns from its own popups whether one of the front's has gone. None is
//!   held longer, whatever becomes of its window (`leave`'s timer), so the memory has the same bound.
//! - **An app drawn smaller** (app_scale.rs) is let go of at once: its popups' places and pixels
//!   are not this file's.

use std::{
    collections::HashSet,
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
    desktop::{
        PopupKind, PopupManager,
        utils::{bbox_from_surface_tree, surface_primary_scanout_output},
    },
    reexports::{
        calloop::timer::{TimeoutAction, Timer},
        pixman,
        wayland_server::{Client, DataInit, DisplayHandle, New, Resource, WEnum, backend::{GlobalId, ObjectId}, protocol::wl_surface::WlSurface},
    },
    utils::{Buffer as BufferCoords, IsAlive, Logical, Physical, Point, Rectangle, Scale, Size, Transform},
    wayland::{Dispatch2, GlobalDispatch2, compositor::with_states, shell::xdg::PopupSurface},
};

use crate::screens::ScreenId;
use crate::blur::{Cache, MaterialDraw, MaterialElement, PxPart, draw_onto, merge, parts_px};
use crate::damage::{App, Counted, share};
use crate::fill::{FillElement, Tint, Tone};
use crate::material::fill_of;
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
/// Every exit has ended by then.
const KEPT: Duration = Duration::from_millis(250);
/// The most pictures made in that time, and so the most held: of popups of the window with the
/// keyboard, and of all the others'.
const PICTURES_FRONT: usize = 12;
const PICTURES_BEHIND: usize = 4;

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
            Exit::Fade => Look { strength: faded(t), size: 1.0 },
        }
    }
}

/// What is left of a fade with reduced motion, `t` seconds after it began.
pub fn faded(t: f64) -> f64 {
    let u = (t / REDUCED).min(1.0);
    1.0 - u * u * (3.0 - 2.0 * u)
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
    /// Its material's parts and fill as the frame drew them.
    pub parts: Vec<PxPart>,
    pub fill: Option<Tone>,
    /// Whether materials are drawn.
    pub material: bool,
    /// The most pixels its picture may have, and the largest side.
    pub room: u64,
    pub max_side: i32,
}

/// A popup that has gone and is still seen.
pub struct Gone {
    /// The screen that last showed it: its picture is of that one's pixels.
    screen: ScreenId,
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

/// A popup the last frame showed, and where: its window's surface, the surface it opened from, its
/// surface's place from its window's (points), and in that frame's pixels, at its scale, on the
/// screen the frame was for.
struct Shown {
    screen: ScreenId,
    popup: PopupSurface,
    root: WlSurface,
    parent: WlSurface,
    from: Point<i32, Logical>,
    at: Point<i32, Physical>,
    scale: f64,
    /// Its material's parts and fill as that frame drew them.
    parts: Vec<PxPart>,
    fill: Option<Tone>,
    /// Its window had the keyboard.
    is_front: bool,
}

/// The surface `gone` goes: what had opened from it is taken as opened from `to`, where it had
/// opened itself. `parents`: the popups leaving, front to back, each one's. Returns its own place
/// among them: right behind those, or in front of all, being the last to go.
fn hand_on<'a, S: PartialEq + Clone + 'a>(parents: impl Iterator<Item = &'a mut S>, gone: &S, to: &S) -> usize {
    let mut at = 0;
    for (i, p) in parents.enumerate() {
        if p == gone {
            *p = to.clone();
            at = i + 1;
        }
    }
    at
}

/// The pictures asked of us in the last `KEPT`, of the front window's popups and of the others':
/// when, and the pixels of each one made. They count for that long whatever becomes of the popup's
/// window, so that closing it gives no room back.
#[derive(Default)]
struct Spent {
    front: Vec<(Instant, u64)>,
    behind: Vec<(Instant, u64)>,
}

impl Spent {
    /// The pixels left of an output's `all` for one more, which is counted from now on; None: there
    /// were as many already as there may be.
    fn room(&mut self, now: Instant, all: u64, is_front: bool) -> Option<u64> {
        let (spent, most, share) = if is_front { (&mut self.front, PICTURES_FRONT, all / 4 * 3) } else { (&mut self.behind, PICTURES_BEHIND, all / 4) };
        spent.retain(|(at, _)| now.saturating_duration_since(*at) < KEPT);
        if spent.len() >= most {
            return None;
        }
        let room = share.saturating_sub(spent.iter().map(|(_, n)| n).sum());
        spent.push((now, 0));
        Some(room)
    }

    /// The last one counted cost `n` pixels.
    fn cost(&mut self, is_front: bool, n: u64) {
        if let Some(last) = if is_front { self.front.last_mut() } else { self.behind.last_mut() } {
            last.1 = n;
        }
    }
}

/// The popups leaving, and the protocol's global.
pub struct Leaving {
    _global: GlobalId,
    /// Front to back: what opened from a popup before it, and else the last to go first.
    pub gone: Vec<Gone>,
    /// Each window's front to back, so a submenu before its menu.
    shown: Vec<Shown>,
    spent: Spent,
    /// The check's: each is drawn as it is this long after it went, and stays so.
    held: Option<Duration>,
    pub stats: Stats,
}

/// For the control socket's `leaving`: since start, the pictures made and the popups that asked
/// and went at once; those destroyed with no picture because no frame held them for it (`unshown`:
/// one already gone by dismissal too) or because their app asked for no exit (`unasked`: a menu
/// replaced by another asks for none); why the last of any of these did; and the last picture's
/// making, in ms, and the pixels it counted for (`Spent`).
#[derive(Default, Clone, serde::Serialize)]
pub struct Stats {
    pub made: u64,
    pub at_once: u64,
    pub unshown: u64,
    pub unasked: u64,
    pub why: Option<String>,
    pub last_ms: f64,
    pub last_cost: u64,
}

impl Leaving {
    pub fn new(dh: &DisplayHandle) -> Leaving {
        Leaving { _global: dh.create_global::<Comp, RougePopupExitManagerV1, _>(2, ExitGlobal), gone: Vec::new(), shown: Vec::new(), spent: Spent::default(), held: None, stats: Stats::default() }
    }

    /// Whether the next frame differs from this one for a popup leaving.
    pub fn runs(&self) -> bool {
        !self.gone.is_empty() && self.held.is_none()
    }

    /// Where the pictures of the popups of `root`'s window that are leaving lie, in points from
    /// its surfaces' origin.
    pub fn places<'a>(&'a self, root: &'a WlSurface) -> impl Iterator<Item = Rectangle<i32, Logical>> + 'a {
        self.gone.iter().filter(move |g| g.root == *root).map(|g| {
            let points = |v: i32| (f64::from(v) / g.scale).floor() as i32;
            let span = |v: i32| ((f64::from(v) / g.scale).ceil() as i32).saturating_add(1);
            Rectangle::new((g.from.x.saturating_add(points(g.at.loc.x)), g.from.y.saturating_add(points(g.at.loc.y))).into(), (span(g.at.size.w), span(g.at.size.h)).into())
        })
    }

    /// The screen is locked (lock.rs): none is seen any more, now or after it.
    pub fn forget(&mut self) {
        self.gone.clear();
        self.shown.clear();
    }

    /// Each as it is now, and those that have ended let go.
    fn look_now(&mut self) {
        let (now, held) = (Instant::now(), self.held);
        self.gone.retain_mut(|g| {
            let look = g.exit.look(held.unwrap_or_else(|| now.saturating_duration_since(g.since)));
            if look != g.look {
                g.look = look;
                g.commit.increment();
            }
            look.strength >= ENDED && g.root.alive()
        });
    }

    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "stats": self.stats,
            "pixels": self.gone.iter().map(Gone::pixels).sum::<u64>(),
            "leaving": self.gone.iter().map(|g| serde_json::json!({ "strength": g.look.strength, "size": g.look.size })).collect::<Vec<_>>(),
        })
    }
}

impl Leaving {
    /// What the screen that goes showed can leave no picture behind.
    pub fn screen_goes(&mut self, screen: ScreenId) {
        self.shown.retain(|s| s.screen != screen);
        self.gone.retain(|g| g.screen != screen);
    }
}

impl Comp {
    /// After each frame: the popups it showed, and where. Only these can leave.
    pub fn popups_shown(&mut self, screen: ScreenId) {
        let scale = self.draw_scale(screen);
        let output = &self.screens[screen].output;
        let area = self.space.output_geometry(output).unwrap_or_default();
        let front = self.keyboard_window().ok().flatten();
        let mut shown: Vec<Shown> = Vec::new();
        for w in self.windows_shown(screen).filter(|w| crate::app_scale::of_window(w) == 1.0) {
            let Some(root) = w.toplevel().map(|t| t.wl_surface()) else { continue };
            let popups: Vec<_> = PopupManager::popups_for_surface(root).collect();
            let Some(loc) = self.space.element_location(w).filter(|_| !popups.is_empty()) else { continue };
            // Its window's surface in the scene (render.rs, `content` and `window_framed`).
            let offset = self.frame_draws.get(&win_id(w)).map(|f| f.offset).unwrap_or_default();
            let geo = crate::shape::geometry(w).loc;
            let along = |loc: i32, geo: i32, offset: i32, area: i32| loc.saturating_sub(geo).saturating_add(offset).saturating_sub(area);
            let base: Point<i32, Logical> = (along(loc.x, geo.x, offset.x, area.loc.x), along(loc.y, geo.y, offset.y, area.loc.y)).into();
            let base: Point<i32, Physical> = base.to_physical_precise_round(scale);
            for (kind, offset) in popups {
                let from = popup_from(w, &kind, offset);
                let PopupKind::Xdg(popup) = kind else { continue };
                let surface = popup.wl_surface();
                // On two screens, it is of the one that shows most of it.
                let seen = with_states(surface, |s| surface_primary_scanout_output(surface, s)).is_some_and(|o| o == *output);
                if let Some(parent) = popup.get_parent_surface().filter(|_| seen) {
                    // Read now: this is in the frame's own pass, so nothing its client commits has
                    // been taken since the frame's elements were made (render.rs, `window_framed`).
                    let at = popup_px(base, from, scale);
                    let (parts, fill) = (parts_px(surface, at, scale), fill_of(surface));
                    let is_front = front.as_ref() == Some(w);
                    shown.push(Shown { screen, popup, root: root.clone(), parent, from, at, scale, parts, fill, is_front });
                }
            }
        }
        // One that has come here from another screen is there no more, though that one has drawn no
        // frame since: so a popup is in the list once, and leaves once.
        self.leaving.shown.retain(|s| s.screen != screen && !shown.iter().any(|n| n.popup.xdg_popup().id() == s.popup.xdg_popup().id()));
        self.leaving.shown.append(&mut shown);
    }

    /// A popup is being destroyed. If the last frame showed it, it leaves.
    pub fn popup_leaves(&mut self, popup: &PopupSurface) {
        let id = popup.xdg_popup().id();
        match self.leaving.shown.iter().position(|s| s.popup.xdg_popup().id() == id) {
            Some(i) => {
                let s = self.leaving.shown.remove(i);
                self.leave(s);
            }
            None => {
                let why = "no frame held it";
                tracing::debug!("a popup goes with no picture: {why}");
                self.leaving.stats.unshown += 1;
                self.leaving.stats.why = Some(why.into());
                if let Some(parent) = popup.get_parent_surface() {
                    hand_on(self.leaving.gone.iter_mut().map(|g| &mut g.parent), popup.wl_surface(), &parent);
                }
            }
        }
    }

    /// The popups the last frame showed and this one will not, their clients having yet to destroy
    /// them: dismissed (a press outside, a change of scale or of the window's mode). They leave
    /// now, so that no frame is without them.
    fn popups_dismissed(&mut self) {
        let mut listed: Option<(WlSurface, HashSet<ObjectId>)> = None;
        let (still, off): (Vec<Shown>, Vec<Shown>) = std::mem::take(&mut self.leaving.shown).into_iter().partition(|s| {
            if listed.as_ref().is_none_or(|(root, _)| *root != s.root) {
                let ids = PopupManager::popups_for_surface(&s.root).filter_map(|(k, _)| if let PopupKind::Xdg(p) = k { Some(p.xdg_popup().id()) } else { None });
                listed = Some((s.root.clone(), ids.collect()));
            }
            listed.as_ref().is_some_and(|(_, ids)| ids.contains(&s.popup.xdg_popup().id()))
        });
        self.leaving.shown = still;
        for s in off {
            self.leave(s);
        }
    }

    /// `s` goes: kept as a picture that leaves, when its client asked for it.
    fn leave(&mut self, s: Shown) {
        let t0 = Instant::now();
        self.leaving.look_now();
        let front = hand_on(self.leaving.gone.iter_mut().map(|g| &mut g.parent), s.popup.wl_surface(), &s.parent);
        let Some(exit) = asked(s.popup.wl_surface()) else {
            let why = "its app asked for no exit";
            tracing::debug!("a popup goes with no picture: {why}");
            self.leaving.stats.unasked += 1;
            self.leaving.stats.why = Some(why.into());
            return;
        };
        match self.keep(s, if self.reduced_motion { Exit::Fade } else { exit }) {
            Ok(gone) => {
                self.leaving.gone.insert(front, gone);
                self.leaving.stats.made += 1;
                // Frames let it go as it ends; this does when none comes for its window (unmapped,
                // out of sight, its client gone), so that no picture is held on.
                let ended = Timer::from_duration(KEPT);
                if let Err(e) = self.handle.insert_source(ended, |_, _, state: &mut Comp| {
                    state.leaving.look_now();
                    TimeoutAction::Drop
                }) {
                    tracing::warn!("a popup's picture goes with the next frame: no timer: {e}");
                }
                self.leaving.stats.last_ms = t0.elapsed().as_secs_f64() * 1000.0;
            }
            Err(why) => {
                tracing::debug!("a popup goes at once: {why}");
                self.leaving.stats.at_once += 1;
                self.leaving.stats.why = Some(why);
            }
        }
    }

    fn keep(&mut self, s: Shown, exit: Exit) -> Result<Gone, String> {
        let Shown { screen, popup, root, parent, from, at, scale, parts, fill, is_front } = s;
        let surface = popup.wl_surface();
        if !surface.alive() || !root.alive() {
            return Err("its surface or its window's is gone".into());
        }
        if !self.backend.is_active() || scale != self.draw_scale(screen) {
            return Err("the screen is not as it was".into());
        }
        let Some(area) = self.space.output_geometry(&self.screens[screen].output) else {
            return Err("its screen is gone".into());
        };
        let out: Size<i32, Physical> = area.size.to_physical_precise_round(scale);
        let now = Instant::now();
        // (Counted before anything is done, so that one that fails is too.)
        let Some(room) = self.leaving.spent.room(now, pixels(Rectangle::from_size(out)), is_front) else {
            return Err("as many as may be were made just now".into());
        };
        // Its size before its buffers are read; none for one so far spread that it has no number.
        let bbox = bbox_from_surface_tree(surface, (0, 0)).size;
        let (w, h) = ((f64::from(bbox.w) * scale).floor(), (f64::from(bbox.h) * scale).floor());
        // Its material's parts are of the frame before, so they may be larger than what it has now.
        let behind = parts.iter().fold(0u64, |n, p| n.saturating_add(pixels(p.rect)));
        if bbox.w <= 0 || bbox.h <= 0 || w.max(h) > f64::from(self.max_texture) || w * h > room as f64 || behind > room {
            return Err(format!("its picture of {w} by {h} pixels, its material of {behind}, is past the bounds"));
        }
        let material = self.material_global.drawn || self.material_global.off_for_failure;
        let last = Last { surface, at, scale, out, tint: self.tint, parts, fill, material, room, max_side: self.max_texture };
        let (picture, place) = self.backend.keep_popup(screen, &last)?;
        let cost = pixels(place).max(behind);
        self.leaving.spent.cost(is_front, cost);
        self.leaving.stats.last_cost = cost;
        let place = Rectangle::new((place.loc.x.saturating_sub(at.x), place.loc.y.saturating_sub(at.y)).into(), place.size);
        // The middle of the popup's window geometry, so without the room of a shadow; kept inside
        // the picture, since the geometry is the client's to name.
        let geo = crate::shape::sane_rect(PopupKind::Xdg(popup).geometry());
        let mid = |g: i32, gs: i32, p: i32, ps: i32| {
            let (p, end) = (f64::from(p), f64::from(p) + f64::from(ps));
            if geo.is_empty() { (p + end) / 2.0 } else { ((f64::from(g) + f64::from(gs) / 2.0) * scale).clamp(p, end) }
        };
        let middle = (mid(geo.loc.x, geo.size.w, place.loc.x, place.size.w), mid(geo.loc.y, geo.size.h, place.loc.y, place.size.h));
        let look = exit.look(Duration::ZERO);
        Ok(Gone { screen, root, parent, from, scale, at: place, middle, picture, exit, since: now, look, id: Id::new(), commit: CommitCounter::default() })
    }

    /// Before each frame: the popups dismissed since the last leave, and each leaving is as it is
    /// now.
    pub fn leaving_prepare(&mut self) {
        self.popups_dismissed();
        self.leaving.look_now();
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
    let app = App::of(last.surface);
    let mut out: Vec<OutElem<R>> = render_elements_from_surface_tree(r, last.surface, last.at, last.scale, 1.0, Kind::Unspecified)
        .into_iter()
        .map(|e| OutElems::Surface(Counted::new(app, e)))
        .collect();
    let region = out.iter().map(|e| e.geometry(Scale::from(last.scale))).reduce(merge).filter(|r| !r.is_empty()).ok_or("it has no picture")?;
    if region.size.w > last.max_side || region.size.h > last.max_side || pixels(region) > last.room {
        return Err(format!("its picture of {} by {} pixels is past the bounds", region.size.w, region.size.h));
    }
    let rects = last.parts.clone();
    out.extend(FillElement::new(last.surface, last.fill, rects.clone(), None, last.tint).map(OutElems::Fill));
    if last.material
        && let Some(mut m) = MaterialElement::new(last.surface, rects, None)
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
    share(&mut elems, last.scale);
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
    share(&mut elems, last.scale);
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
    fn request(&self, comp: &mut Comp, client: &Client, res: &RougePopupExitManagerV1, req: mgr::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        match req {
            mgr::Request::Destroy => {}
            mgr::Request::Finish { surface } => comp.finish_popup(&client.id(), &surface),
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
    fn the_last_to_go_is_in_front_but_behind_what_opened_from_it() {
        let mut parents: Vec<char> = Vec::new();
        let mut goes = |gone: char, to: char| {
            let at = hand_on(parents.iter_mut(), &gone, &to);
            parents.insert(at, to);
            (at, parents.iter().collect::<String>())
        };
        // Of the window w: a, then b; then c opened from b goes before b, and d from c before c.
        assert_eq!(goes('a', 'w'), (0, "w".into()));
        assert_eq!(goes('d', 'c'), (0, "cw".into()));
        assert_eq!(goes('c', 'b'), (1, "bbw".into()));
        assert_eq!(goes('b', 'w'), (2, "wwww".into()));
        assert_eq!(goes('e', 'w'), (0, "wwwww".into()));
    }

    #[test]
    fn what_was_made_counts_for_a_quarter_of_a_second() {
        let t = Instant::now();
        let mut s = Spent::default();
        let at = |ms| t + Duration::from_millis(ms);
        for (is_front, all, most) in [(true, 75, PICTURES_FRONT), (false, 25, PICTURES_BEHIND)] {
            assert_eq!(s.room(at(0), 100, is_front), Some(all));
            s.cost(is_front, 15);
            assert_eq!(s.room(at(200), 100, is_front), Some(all - 15));
            s.cost(is_front, 5);
            assert_eq!(s.room(at(249), 100, is_front), Some(all - 20));
            assert_eq!(s.room(at(250), 100, is_front), Some(all - 5));
            // (Three so far; a failed one, which cost nothing, counts as well.)
            for _ in 3..most {
                assert_eq!(s.room(at(251), 100, is_front), Some(all - 5));
            }
            assert_eq!(s.room(at(252), 100, is_front), None);
            assert_eq!(s.room(at(501), 100, is_front), Some(all));
        }
        // Neither has any of the other's.
        for _ in 0..20 {
            s.room(at(1000), 100, false);
        }
        assert_eq!((s.room(at(1000), 100, false), s.room(at(1000), 100, true)), (None, Some(75)));
        for exit in [Exit::Standard, Exit::Fade] {
            assert!(exit.look(KEPT).strength < ENDED);
        }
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
