//! A popup or a window that has gone, seen for a moment more: the fade the compositor draws. A
//! popup's is asked for by its client (T769: `rouge_popup_exit_v1`,
//! protocols/rouge-popup-exit-v1.xml); a window's is the desktop's own, for any app (T1116).
//!
//! Popups:
//!
//! - **Why here.** A popup holds the keyboard and the next press until it is destroyed, so a
//!   client cannot keep one for the time of a fade: the press after a menu closes would be lost.
//!   It destroys the popup at once, and what is still seen of it is a picture of ours. The picture
//!   is no surface: nothing finds it under the pointer, and no key goes to it.
//! - **Who.** A popup of a window that the last frame showed (`Comp::leaving_shown`), and whose
//!   client asked for it on its surface (`asked`). What was asked last holds when it goes, since the
//!   compositor may dismiss one at any time.
//! - **When.** As it is destroyed (`popup_leaves`); or, dismissed by a press outside, before the
//!   next frame (`popups_dismissed`), its client having yet to destroy it.
//! - **The picture** is made once, then: its surfaces as last committed, its fill, and its material
//!   with the blur the last frame had, into a texture of our own (`keep_gles`, `keep_pixman`). So parts that overlap fade as one, and no buffer of the client's is held.
//! - **The motion** is the standard exit (D229, kit/design/motion.md): a spring with no bounce of
//!   `DURATION`, down to `SIZE` of the popup's size about its middle; with reduced motion, a fade
//!   in place. The numbers are the desktop's: a client names none.
//! - **Its place** is the popup's own from its window's surface, so it moves with the window. It
//!   is drawn over the popup it opened from while that one is open, else over the window and under
//!   the window's open popups (render.rs, `window_framed`; `hand_on` for the order).
//! - **Frames.** While one is leaving, each frame asks for the next (`Comp::after_frame`); the
//!   frame that finds it ended draws without it, and asks for none.
//! - **Bounds.** In any quarter of a second, at most `PICTURES_MAX` pictures are made, together of at
//!   most one output's pixels (`Spent`); a popup that would go past either goes at once. None is
//!   held longer, so the memory has the same bound.
//!
//! Windows, where they differ (docs/proposals/window-motion.md):
//!
//! - **When** (`window_leaves`). As its toplevel is destroyed, its surface still there; or before
//!   the commit that takes its picture away is applied (`watch`), since nothing of it can be read
//!   after. An app that died leaves nothing to read: its window goes at once.
//! - **Who.** One that the last frame showed, but for a full-screen one.
//! - **The picture** is the whole window as `window_framed` draws it: its bar, corners, shadow and
//!   material, and its popups, open or leaving, which then have none of their own.
//! - **Its place** is where it was, over the window it lay on (`over`): a window that opens or
//!   comes forward meanwhile is in front of it. Its surface shown again ends it.
//! - **Bounds** of their own: `WINDOWS_MAX` in a quarter of a second, together of one output's
//!   pixels as they are seen while they shrink (`reach`).
//! - **On pixman** a large one is made at its size of the moment first, and then faded
//!   (`prepass_pixman`): scaling and fading in one takes it more than twice as long.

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
            Bind, ContextId, Frame as _, ImportAll, ImportMem, Offscreen, Renderer, Texture, TextureFilter,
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
        PopupKind, PopupManager, Window,
        utils::{bbox_from_surface_tree, surface_primary_scanout_output},
    },
    reexports::{
        pixman,
        wayland_server::{Client, DataInit, DisplayHandle, New, Resource, WEnum, backend::{GlobalId, ObjectId}, protocol::wl_surface::WlSurface},
    },
    utils::{Buffer as BufferCoords, IsAlive, Logical, Physical, Point, Rectangle, Scale, Size, Transform},
    wayland::{
        Dispatch2, GlobalDispatch2,
        compositor::{BufferAssignment, SurfaceAttributes, add_pre_commit_hook, with_states},
        shell::xdg::PopupSurface,
    },
};

use crate::blur::{Cache, MaterialDraw, MaterialElement, draw_onto, merge, parts_px};
use crate::damage::{App, Counted, share};
use crate::fill::{FillElement, Tint};
use crate::frames::Frame;
use crate::render::{Around, OutElem, OutElems, RoundDraw, popup_from, popup_px, window_framed};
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
/// The most pictures made in that time, and so the most held.
const PICTURES_MAX: usize = 16;
/// The same, of windows.
const WINDOWS_MAX: usize = 4;
/// The pictures' pixels on pixman: the screen's own order (udev.rs, its first choice), and the only
/// one that pixman has a fast way to scale smoothly.
const PIXMAN_ORDER: Fourcc = Fourcc::Argb8888;
/// A picture of fewer pixels than this is scaled and faded in one on pixman too.
const STEP_MIN: u64 = 1 << 18;

/// How a popup or a window leaves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Exit {
    Standard,
    Fade,
}

/// How what leaves is drawn at a moment: its strength, and its size of its own.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Look {
    strength: f64,
    size: f64,
}

impl Exit {
    /// Its look `t` after it went.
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

/// A picture of what has gone, of the renderer that drew it.
pub enum Picture {
    Gles(GlesTexture),
    Pixman(PixmanTexture),
}

/// What goes.
#[derive(Clone, Copy)]
pub enum What<'a> {
    /// A popup's surface, and where it is in the pass's pixels.
    Popup(&'a WlSurface, Point<i32, Physical>),
    Window {
        window: &'a Window,
        frame: &'a Frame,
        /// Its surfaces' origin from the output's, and the output's own, in points.
        rel: Point<i32, Logical>,
        origin: Point<i32, Logical>,
        /// The popups leaving.
        gone: &'a [Gone],
        /// Nothing further out is kept, in the pass's pixels.
        within: Rect,
    },
}

/// It as the last frame showed it, for its picture.
pub struct Last<'a> {
    pub what: What<'a>,
    pub scale: f64,
    /// The pass's pixels.
    pub out: Size<i32, Physical>,
    pub tint: Tint,
    /// Whether materials are drawn.
    pub material: bool,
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
    kept: Kept,
}

/// A window that has gone and is still seen.
pub struct GoneWindow {
    surface: WlSurface,
    /// The window it is drawn right over; none: it is under them all.
    over: Option<u64>,
    kept: Kept,
}

/// The picture of what has gone, and how it is drawn now.
struct Kept {
    /// The scale of its picture, and in the picture's pixels, from the popup's surface or the
    /// output's corner: where the picture is, and the middle it shrinks about.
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

impl Kept {
    fn new(scale: f64, at: Rect, middle: (f64, f64), picture: Picture, exit: Exit, since: Instant) -> Kept {
        Kept { scale, at, middle, picture, exit, since, look: exit.look(Duration::ZERO), id: Id::new(), commit: CommitCounter::default() }
    }

    /// Where it is drawn, in the pass's pixels: `o` the popup's surface there, or the output's corner.
    fn place(&self, o: Point<i32, Physical>, scale: f64) -> Rect {
        placed(self.at, self.middle, self.look.size, scale / self.scale, o)
    }

    /// As it is at `now`, or `held` that long after it went. False: it has ended.
    fn look_at(&mut self, now: Instant, held: Option<Duration>) -> bool {
        let look = self.exit.look(held.unwrap_or_else(|| now.saturating_duration_since(self.since)));
        if look != self.look {
            self.look = look;
            self.commit.increment();
        }
        look.strength >= ENDED
    }

    fn report(&self) -> serde_json::Value {
        serde_json::json!({ "strength": self.look.strength, "size": self.look.size })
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

/// What of a pass of `out` pixels is seen of a picture as it shrinks about `middle`: the output
/// enlarged about it, so that no edge the output cut comes into view.
fn reach(out: Size<i32, Physical>, middle: (f64, f64)) -> Rect {
    let from = |m: f64| (m - m / SIZE).floor() as i32;
    let long = |v: i32| (f64::from(v) / SIZE).ceil() as i32 + 1;
    Rectangle::new((from(middle.0), from(middle.1)).into(), (long(out.w), long(out.h)).into())
}

/// The window `gone` goes, and lay over `below`: what had gone from over it is taken as over
/// `below`, and stays in front of it; what had gone from between them stays behind it. `over`: of
/// each, front to back. Returns its own place among them.
fn move_down<T>(all: &mut Vec<T>, over: impl Fn(&mut T) -> &mut Option<u64>, gone: u64, below: Option<u64>) -> usize {
    let (mut front, mut rest) = (Vec::new(), Vec::new());
    for mut g in all.drain(..) {
        if *over(&mut g) == Some(gone) {
            *over(&mut g) = below;
            front.push(g);
        } else {
            rest.push(g);
        }
    }
    let at = front.len();
    front.append(&mut rest);
    *all = front;
    at
}

/// A window the last frame showed, and where it was in it, at its scale.
struct ShownWindow {
    id: u64,
    loc: Point<i32, Logical>,
    scale: f64,
}

/// A popup the last frame showed, and where: its window's surface, the surface it opened from, its
/// surface's place from its window's (points), and in that frame's pixels, at its scale.
struct Shown {
    popup: PopupSurface,
    root: WlSurface,
    parent: WlSurface,
    from: Point<i32, Logical>,
    at: Point<i32, Physical>,
    scale: f64,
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

/// The pictures asked of us in the last `KEPT`: when, and the pixels of each one made. They count
/// for that long whatever becomes of the popup's window, so that closing it gives no room back.
#[derive(Default)]
struct Spent(Vec<(Instant, u64)>);

impl Spent {
    /// The pixels left of `all`; an error when there were `most` already.
    fn room(&mut self, now: Instant, all: u64, most: usize) -> Result<u64, String> {
        self.0.retain(|(at, _)| now.saturating_duration_since(*at) < KEPT);
        if self.0.len() >= most {
            return Err(format!("{most} were made just now"));
        }
        // Counted before anything is done, so that one that fails is too.
        let left = all.saturating_sub(self.0.iter().map(|(_, n)| n).sum());
        self.0.push((now, 0));
        Ok(left)
    }

    /// The last one is of so many pixels.
    fn made(&mut self, pixels: u64) {
        if let Some(s) = self.0.last_mut() {
            s.1 = pixels;
        }
    }
}

/// The popups and the windows leaving, and the protocol's global.
pub struct Leaving {
    _global: GlobalId,
    /// Front to back: what opened from a popup before it, and else the last to go first.
    pub gone: Vec<Gone>,
    /// Each window's front to back, so a submenu before its menu.
    shown: Vec<Shown>,
    spent: Spent,
    /// The windows, front to back among those over the same one.
    pub windows: Vec<GoneWindow>,
    windows_shown: Vec<ShownWindow>,
    windows_spent: Spent,
    /// The check's: each is drawn as it is this long after it went, and stays so.
    held: Option<Duration>,
    pub stats: Stats,
    pub window_stats: Stats,
}

/// For the control socket's `leaving`, of the popups that asked for an exit and of the windows:
/// since start, the pictures made and those that went at once, with why the last did; and the last
/// picture's making, in ms.
#[derive(Default, Clone, serde::Serialize)]
pub struct Stats {
    pub made: u64,
    pub at_once: u64,
    pub why: Option<String>,
    pub last_ms: f64,
}

impl Stats {
    /// One went, `t0` the moment it began to: its picture, if one was made.
    fn count<T>(&mut self, what: &str, t0: Instant, kept: Result<T, String>) -> Option<T> {
        match kept {
            Ok(kept) => {
                self.made += 1;
                self.last_ms = t0.elapsed().as_secs_f64() * 1000.0;
                Some(kept)
            }
            Err(why) => {
                tracing::debug!("{what} goes at once: {why}");
                self.at_once += 1;
                self.why = Some(why);
                None
            }
        }
    }
}

impl Leaving {
    pub fn new(dh: &DisplayHandle) -> Leaving {
        Leaving {
            _global: dh.create_global::<Comp, RougePopupExitManagerV1, _>(1, ExitGlobal),
            gone: Vec::new(),
            shown: Vec::new(),
            spent: Spent::default(),
            windows: Vec::new(),
            windows_shown: Vec::new(),
            windows_spent: Spent::default(),
            held: None,
            stats: Stats::default(),
            window_stats: Stats::default(),
        }
    }

    /// Whether the next frame differs from this one for what is leaving.
    pub fn runs(&self) -> bool {
        !(self.gone.is_empty() && self.windows.is_empty()) && self.held.is_none()
    }

    /// The window of `surface` is shown again: what is still seen of it as it was ends.
    pub fn is_back(&mut self, surface: &WlSurface) {
        self.windows.retain(|g| g.surface != *surface);
    }

    /// Each as it is now, and those that have ended let go.
    fn look_now(&mut self) {
        let (now, held) = (Instant::now(), self.held);
        self.gone.retain_mut(|g| g.kept.look_at(now, held) && g.root.alive());
        self.windows.retain_mut(|g| g.kept.look_at(now, held));
    }

    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "stats": self.stats,
            "pixels": self.gone.iter().map(|g| pixels(g.kept.at)).sum::<u64>(),
            "leaving": self.gone.iter().map(|g| g.kept.report()).collect::<Vec<_>>(),
            "window_stats": self.window_stats,
            "window_pixels": self.windows.iter().map(|g| pixels(g.kept.at)).sum::<u64>(),
            "windows": self.windows.iter().map(|g| g.kept.report()).collect::<Vec<_>>(),
        })
    }
}

impl Comp {
    /// After each frame: the windows and the popups it showed, and where. Only these can leave.
    pub fn leaving_shown(&mut self) {
        let (screen, scale) = (self.output_rect(), self.draw_scale());
        self.leaving.shown.clear();
        self.leaving.windows_shown.clear();
        for w in self.space.elements() {
            let Some(root) = w.toplevel().map(|t| t.wl_surface()) else { continue };
            if let Some(loc) = self.space.element_location(w)
                && with_states(root, |s| surface_primary_scanout_output(root, s)).is_some()
            {
                self.leaving.windows_shown.push(ShownWindow { id: win_id(w), loc, scale });
            }
            let popups: Vec<_> = PopupManager::popups_for_surface(root).collect();
            let Some(loc) = self.space.element_location(w).filter(|_| !popups.is_empty()) else { continue };
            // Its window's surface in the scene (render.rs, `content` and `window_framed`).
            let offset = self.frame_draws.get(&win_id(w)).map(|f| f.offset).unwrap_or_default();
            let base: Point<i32, Physical> = (loc - crate::shape::geometry(w).loc + offset - screen.loc).to_physical_precise_round(scale);
            for (kind, offset) in popups {
                let from = popup_from(w, &kind, offset);
                let PopupKind::Xdg(popup) = kind else { continue };
                let surface = popup.wl_surface();
                let seen = with_states(surface, |s| surface_primary_scanout_output(surface, s)).is_some();
                if let Some(parent) = popup.get_parent_surface().filter(|_| seen) {
                    self.leaving.shown.push(Shown { popup, root: root.clone(), parent, from, at: popup_px(base, from, scale), scale });
                }
            }
        }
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
        let Some(exit) = asked(s.popup.wl_surface()) else { return };
        let kept = self.keep(s, if self.reduced_motion { Exit::Fade } else { exit });
        if let Some(gone) = self.leaving.stats.count("a popup", t0, kept) {
            self.leaving.gone.insert(front, gone);
        }
    }

    fn keep(&mut self, s: Shown, exit: Exit) -> Result<Gone, String> {
        let Shown { popup, root, parent, from, at, scale } = s;
        let surface = popup.wl_surface();
        if !surface.alive() || !root.alive() {
            return Err("its surface or its window's is gone".into());
        }
        if !self.backend.is_active() || scale != self.draw_scale() {
            return Err("the screen is not as it was".into());
        }
        let out: Size<i32, Physical> = self.output_rect().size.to_physical_precise_round(scale);
        let now = Instant::now();
        let room = self.leaving.spent.room(now, pixels(Rectangle::from_size(out)), PICTURES_MAX)?;
        // Its size before its buffers are read.
        let bbox = bbox_from_surface_tree(surface, (0, 0)).size;
        let (w, h) = ((f64::from(bbox.w) * scale).floor(), (f64::from(bbox.h) * scale).floor());
        if w.max(h) > f64::from(self.max_texture) || w * h > room as f64 {
            return Err(format!("its picture of {w} by {h} pixels is past the bounds"));
        }
        let material = self.material_global.drawn || self.material_global.off_for_failure;
        let last = Last { what: What::Popup(surface, at), scale, out, tint: self.tint, material, room, max_side: self.max_texture };
        let (picture, place) = self.backend.keep(&last)?;
        self.leaving.spent.made(pixels(place));
        let place = Rectangle::new((place.loc.x.saturating_sub(at.x), place.loc.y.saturating_sub(at.y)).into(), place.size);
        // The middle of the popup's window geometry, so without the room of a shadow; kept inside
        // the picture, since the geometry is the client's to name.
        let geo = crate::shape::sane_rect(PopupKind::Xdg(popup).geometry());
        let mid = |g: i32, gs: i32, p: i32, ps: i32| {
            let (p, end) = (f64::from(p), f64::from(p) + f64::from(ps));
            if geo.is_empty() { (p + end) / 2.0 } else { ((f64::from(g) + f64::from(gs) / 2.0) * scale).clamp(p, end) }
        };
        let middle = (mid(geo.loc.x, geo.size.w, place.loc.x, place.size.w), mid(geo.loc.y, geo.size.h, place.loc.y, place.size.h));
        Ok(Gone { root, parent, from, kept: Kept::new(scale, place, middle, picture, exit, now) })
    }

    /// A shown window is about to go, by `watch` or as its toplevel is destroyed: still among the
    /// windows, its popups still its own.
    pub fn window_leaves(&mut self, w: &Window) {
        let (Some(root), true) = (w.toplevel().map(|t| t.wl_surface()), self.space.element_location(w).is_some()) else { return };
        let (t0, id) = (Instant::now(), win_id(w));
        self.leaving.look_now();
        let kept = self.keep_window(w, id);
        // Its popups are in its picture, or go at once with it.
        self.leaving.gone.retain(|g| g.root != *root);
        self.leaving.shown.retain(|s| s.root != *root);
        self.leaving.windows_shown.retain(|s| s.id != id);
        let below = self.space.elements().take_while(|b| *b != w).last().map(win_id);
        let at = move_down(&mut self.leaving.windows, |g| &mut g.over, id, below);
        if let Some(kept) = self.leaving.window_stats.count("a window", t0, kept) {
            self.leaving.windows.insert(at, GoneWindow { surface: root.clone(), over: below, kept });
        }
    }

    fn keep_window(&mut self, w: &Window, id: u64) -> Result<Kept, String> {
        let (Some(tl), Some(now_at)) = (w.toplevel(), self.space.element_location(w)) else { return Err("it is not shown".into()) };
        if !tl.wl_surface().alive() {
            return Err("its app is gone".into());
        }
        let Some(&ShownWindow { loc, scale, .. }) = self.leaving.windows_shown.iter().find(|s| s.id == id) else {
            return Err("the last frame did not show it".into());
        };
        if !self.backend.is_active() || scale != self.draw_scale() {
            return Err("the screen is not as it was".into());
        }
        if matches!(crate::mode::mode_of(w), crate::mode::Mode::Fullscreen { .. }) {
            return Err("it is full screen".into());
        }
        let screen = self.output_rect();
        let out: Size<i32, Physical> = screen.size.to_physical_precise_round(scale);
        // Its middle: its frame's, or its content's.
        let geo = crate::shape::geometry(w);
        let body = self.frame_rect(w).unwrap_or(Rectangle::new(now_at, geo.size));
        let mid = |at: i32, size: i32, now: i32, was: i32, o: i32| (f64::from(at) + f64::from(size) / 2.0 - f64::from(now) + f64::from(was) - f64::from(o)) * scale;
        let middle = (mid(body.loc.x, body.size.w, now_at.x, loc.x, screen.loc.x), mid(body.loc.y, body.size.h, now_at.y, loc.y, screen.loc.y));
        let within = reach(out, middle);
        let now = Instant::now();
        let room = self.leaving.windows_spent.room(now, pixels(within), WINDOWS_MAX)?;
        let bare = Frame::default();
        let frame = self.frame_draws.get(&id).unwrap_or(&bare);
        let rel = loc - geo.loc + frame.offset - screen.loc;
        let what = What::Window { window: w, frame, rel, origin: screen.loc, gone: &self.leaving.gone, within };
        let material = self.material_global.drawn || self.material_global.off_for_failure;
        let last = Last { what, scale, out, tint: self.tint, material, room, max_side: self.max_texture };
        let (picture, place) = self.backend.keep(&last)?;
        self.leaving.windows_spent.made(pixels(place));
        let exit = if self.reduced_motion { Exit::Fade } else { Exit::Standard };
        Ok(Kept::new(scale, place, middle, picture, exit, now))
    }

    /// Before each frame: the popups dismissed since the last leave, and each leaving is as it is
    /// now. A window's picture is of the output as it was: at another scale it ends.
    pub fn leaving_prepare(&mut self) {
        self.popups_dismissed();
        self.leaving.look_now();
        let scale = self.draw_scale();
        self.leaving.windows.retain(|g| g.kept.scale == scale);
    }

    /// The check's: every fade held at `t`, or let run.
    pub fn hold_leaving(&mut self, t: Option<Duration>) {
        self.leaving.held = t;
        self.schedule_redraw();
    }
}

/// Whether `watch` is on a surface.
struct Watched;

/// A toplevel is made on `surface`: from now on, as a commit is about to take its picture away,
/// its window leaves. The hook stays with the surface, which may be given several toplevels.
pub fn watch(surface: &WlSurface) {
    if !with_states(surface, |s| s.data_map.insert_if_missing_threadsafe(|| Watched)) {
        return;
    }
    add_pre_commit_hook::<Comp, _>(surface, |state, _, surface| {
        let is_removed = with_states(surface, |s| {
            let mut attributes = s.cached_state.get::<SurfaceAttributes>();
            matches!(attributes.pending().buffer, Some(BufferAssignment::Removed))
        });
        if is_removed && let Some(w) = state.window_for_surface(surface) {
            state.window_leaves(&w);
        }
    });
}

/// The windows leaving, of those over a window (its number) or under them all that `here` accepts,
/// front to back.
pub fn draw_windows<R>(r: &mut R, out: &mut Vec<OutElem<R>>, gone: &[GoneWindow], scale: f64, here: impl Fn(Option<u64>) -> bool)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    for g in gone.iter().filter(|g| here(g.over)) {
        push(r, out, &g.kept, Point::default(), scale);
    }
}

fn push<R>(r: &mut R, out: &mut Vec<OutElem<R>>, kept: &Kept, o: Point<i32, Physical>, scale: f64)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    if let Some(tex) = R::kept(&kept.picture) {
        out.push(OutElems::Leaving(LeavingElement::new(r.context_id(), tex.clone(), kept, kept.place(o, scale))));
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
        push(r, out, &g.kept, popup_px(base, g.from, scale), scale);
    }
}

/// What leaves, in the scene: its picture, on the pixels it is given.
pub struct LeavingElement<T: Texture> {
    inner: TextureRenderElement<T>,
    /// The texture `inner` draws.
    tex: T,
    geo: Rect,
    commit: CommitCounter,
}

impl<T: Texture + Clone> LeavingElement<T> {
    fn new(context: ContextId<T>, tex: T, kept: &Kept, geo: Rect) -> LeavingElement<T> {
        LeavingElement { inner: faded(kept.id.clone(), context, tex.clone(), kept.look.strength as f32), tex, geo, commit: kept.commit }
    }
}

fn faded<T: Texture>(id: Id, context: ContextId<T>, tex: T, strength: f32) -> TextureRenderElement<T> {
    TextureRenderElement::from_static_texture(id, context, (0.0, 0.0), tex, 1, Transform::Normal, Some(strength), None, None, None, Kind::Unspecified)
}

/// The large pictures leaving in a pass on pixman, each made at its size of the moment, so that
/// the pass has only to fade it. One that cannot be made is scaled as it is faded.
pub fn prepass_pixman(r: &mut PixmanRenderer, elems: &mut [OutElem<PixmanRenderer>]) {
    for e in elems {
        if let OutElems::Leaving(l) = e
            && pixels(l.geo) >= STEP_MIN
            && l.inner.alpha() < 1.0
            && let Err(why) = l.step(r)
        {
            tracing::debug!("a leaving picture is scaled as it is faded: {why}");
        }
    }
}

impl LeavingElement<PixmanTexture> {
    fn step(&mut self, r: &mut PixmanRenderer) -> Result<(), String> {
        let (src, size) = (self.inner.src(), self.geo.size);
        if src.size == (f64::from(size.w), f64::from(size.h)).into() {
            return Ok(());
        }
        r.upscale_filter(TextureFilter::Linear).map_err(|e| format!("{e:?}"))?;
        let mut image = Offscreen::<pixman::Image<'static, 'static>>::create_buffer(r, PIXMAN_ORDER, (size.w, size.h).into()).map_err(|e| format!("{e:?}"))?;
        {
            let mut target = r.bind(&mut image).map_err(|e| format!("{e:?}"))?;
            let mut frame = r.render(&mut target, size, Transform::Normal).map_err(|e| format!("{e:?}"))?;
            let whole = Rectangle::from_size(size);
            frame.render_texture_from_to(&self.tex, src, whole, &[whole], &[], Transform::Normal, 1.0).map_err(|e| format!("{e:?}"))?;
            let _ = frame.finish().map_err(|e| format!("{e:?}"))?;
        }
        self.tex = PixmanTexture::from(image);
        self.inner = faded(self.inner.id().clone(), r.context_id(), self.tex.clone(), self.inner.alpha());
        Ok(())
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

/// What the last frame drew of it, front to back, each material with the blur it had, and the box of
/// it.
fn parts<R>(r: &mut R, last: &Last<'_>, blur: &Cache<R::TextureId>) -> Result<(Vec<OutElem<R>>, Rect), String>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let mut out: Vec<OutElem<R>> = Vec::new();
    let mut within = None;
    match last.what {
        What::Popup(surface, at) => {
            let app = App::of(surface);
            out.extend(render_elements_from_surface_tree(r, surface, at, last.scale, 1.0, Kind::Unspecified).into_iter().map(|e| OutElems::Surface(Counted::new(app, e))));
        }
        What::Window { window, frame, rel, origin, gone, within: w } => {
            let around = Around { material: last.material, tint: last.tint, is_grabbed: false, is_focused: false, gone };
            window_framed(r, &mut out, window, frame, rel, origin, last.scale, &around);
            within = Some(w);
        }
    }
    let boxes = out.iter().map(|e| e.geometry(Scale::from(last.scale)));
    let region = match within {
        // (Each on its own: a surface may be placed as far as its client likes.)
        Some(w) => boxes.filter_map(|b| b.intersection(w)).reduce(merge),
        None => boxes.reduce(merge),
    };
    let region = region.filter(|r| !r.is_empty()).ok_or("it has no picture")?;
    if region.size.w > last.max_side || region.size.h > last.max_side || pixels(region) > last.room {
        return Err(format!("its picture of {} by {} pixels is past the bounds", region.size.w, region.size.h));
    }
    if let What::Popup(surface, at) = last.what {
        let rects = parts_px(surface, at, last.scale);
        out.extend(FillElement::new(surface, rects.clone(), None, last.tint).map(OutElems::Fill));
        if last.material {
            out.extend(MaterialElement::new(surface, rects, None).map(OutElems::Material));
        }
    }
    out.retain_mut(|e| if let OutElems::Material(m) = e { blur.as_drawn(m, last.scale, last.out) } else { true });
    Ok((out, region))
}

/// Nothing: what a picture has where nothing of it is drawn.
const CLEAR: [f32; 4] = [0.0; 4];

/// The picture of what goes as the last frame drew it, and its place in the pass's pixels.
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
    let mut image = Offscreen::<pixman::Image<'static, 'static>>::create_buffer(r, PIXMAN_ORDER, size).map_err(|e| format!("{e:?}"))?;
    {
        let mut target = r.bind(&mut image).map_err(|e| format!("{e:?}"))?;
        draw_onto::<PixmanRenderer>(r, &mut target, &elems, region, last.scale, CLEAR)?;
    }
    Ok((Picture::Pixman(PixmanTexture::from(image)), region))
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
        let after = |ms| t + Duration::from_millis(ms);
        assert_eq!(s.room(t, 100, 4), Ok(100));
        s.made(60);
        assert_eq!(s.room(after(200), 100, 4), Ok(40));
        s.made(30);
        assert_eq!(s.room(after(249), 100, 4), Ok(10));
        assert_eq!(s.room(after(250), 100, 4), Ok(70));
        // Those that came to nothing count too.
        assert_eq!(s.room(after(250), 100, 4), Ok(70));
        assert!(s.room(after(251), 100, 4).is_err());
        assert_eq!(s.room(after(500), 100, 4), Ok(100));
        for exit in [Exit::Standard, Exit::Fade] {
            assert!(exit.look(KEPT).strength < ENDED);
        }
    }

    #[test]
    fn a_window_that_goes_stays_where_it_was_among_those_gone() {
        // Windows 1 to 4, bottom to top. What has gone, front to back: (which, over which).
        let mut gone: Vec<(u64, Option<u64>)> = Vec::new();
        let mut goes = |w: u64, below: Option<u64>| {
            let at = move_down(&mut gone, |g| &mut g.1, w, below);
            gone.insert(at, (w, below));
            gone.clone()
        };
        assert_eq!(goes(4, Some(3)), [(4, Some(3))]);
        // From between 1 and 3: behind 3, which is still there.
        assert_eq!(goes(2, Some(1)), [(2, Some(1)), (4, Some(3))]);
        // 3 goes: 4 stays in front of it, and 2 behind.
        assert_eq!(goes(3, Some(1)), [(4, Some(1)), (3, Some(1)), (2, Some(1))]);
        assert_eq!(goes(1, None), [(4, None), (3, None), (2, None), (1, None)]);
    }

    #[test]
    fn no_edge_the_output_cut_comes_into_view() {
        let out: Size<i32, Physical> = (1280, 800).into();
        for middle in [(640.0, 400.0), (0.0, 0.0), (1280.0, 790.5), (-300.0, 900.0)] {
            let kept = reach(out, middle);
            let last = placed(kept, middle, SIZE, 1.0, Point::default());
            assert!(last.contains_rect(Rectangle::from_size(out)), "{middle:?}: {last:?}");
            assert_eq!(kept.size, (1335, 835).into());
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
