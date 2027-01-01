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
//! - **On two screens** it leaves on the one that shows most of it, and is gone at once on the other.
//! - **Bounds** of their own: `WINDOWS_MAX` in a quarter of a second, together of one output's
//!   pixels as they are seen while they shrink (`reach`); on pixman, of `MOVING_MAX` with those that
//!   enter.
//! - **While it still enters** (entering.rs) it goes from how it is, at the speed it has (`Start`).
//! - **On pixman** a large one is made at its size of the moment first, and then faded
//!   (`prepass_pixman`): scaling and fading in one takes it more than twice as long. And one of
//!   more than `MOVING_MAX` is kept at half its size (`halved`; T2439), which is hardly seen while it moves:
//!   it holds a quarter of the pixels. One at a time, since a frame still draws it as large as it is.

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
        calloop::timer::{TimeoutAction, Timer},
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

use crate::app_scale::Placed;
use crate::screens::ScreenId;
use crate::capture::{Capture, Mark, shown};
use crate::blur::{Cache, MaterialDraw, MaterialElement, PxPart, draw_onto, merge, parts_px};
use crate::damage::{App, Counted, share};
use crate::fill::{Colors, FillElement, Tone};
use crate::frames::Frame;
use crate::material::fill_of;
use crate::render::{Around, OutElem, OutElems, RoundDraw, popup_from, popup_px, window_framed};
use crate::state::{Comp, win_id};
use crate::to_dock::Ways;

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

pub(crate) type Rect = Rectangle<i32, Physical>;

/// The standard exit's spring (`--motion-appear`'s second number, kit/design/theme.css):
/// its duration as a spring's is given, 2π over its frequency. It has no bounce.
const DURATION: f64 = 0.2;
/// The size it leaves to, of its own.
pub(crate) const SIZE: f64 = 0.96;
/// The fade with reduced motion: how long, eased at both ends (kit/design/motion.md, section 7).
const REDUCED: f64 = 0.18;
/// Less than this of its strength is less than one step of a screen's 255: it has ended.
pub(crate) const ENDED: f64 = 1.0 / 255.0;
/// Every exit has ended by then.
const KEPT: Duration = Duration::from_millis(250);
/// The most pictures made in that time, and so the most held: of popups of the window with the
/// keyboard, and of all the others'.
const PICTURES_FRONT: usize = 12;
const PICTURES_BEHIND: usize = 4;
/// The same, of windows.
const WINDOWS_MAX: usize = 4;
/// On pixman, the most pixels that the pictures of windows that come or go hold at a time: what it can
/// scale and fade in a frame.
pub(crate) const MOVING_MAX: u64 = 4_000_000;
/// The pixels of a halved picture that are drawn at a time.
const BAND: i32 = 1 << 20;
/// The pictures' pixels on pixman: the screen's own order (udev.rs, its first choice), and the only
/// one that pixman has a fast way to scale smoothly.
pub(crate) const PIXMAN_ORDER: Fourcc = Fourcc::Argb8888;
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
pub(crate) struct Look {
    pub strength: f64,
    pub size: f64,
}

/// How a thing is as it goes: its strength, and how fast that grows, a second. Not at rest for a
/// window that was still on its way in (entering.rs).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Start {
    pub strength: f64,
    pub speed: f64,
}

const AT_REST: Start = Start { strength: 1.0, speed: 0.0 };

impl Exit {
    /// Its look `t` after it went, from how it was.
    fn look(self, from: Start, t: Duration) -> Look {
        let t = t.as_secs_f64();
        match self {
            Exit::Standard => {
                // What is left of the way: a critically damped spring.
                let w = TAU / DURATION;
                let left = ((from.strength + (from.speed + w * from.strength) * t) * (-w * t).exp()).clamp(0.0, 1.0);
                Look { strength: left, size: SIZE + (1.0 - SIZE) * left }
            }
            Exit::Fade => Look { strength: from.strength * faded(t), size: 1.0 },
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

/// Whether its client has said of its popup that it goes at once: a menu that another replaces says so
/// (replaced.rs). One that never asked for anything has not said it.
pub(crate) fn told_at_once(surface: &WlSurface) -> bool {
    with_states(surface, |s| s.data_map.get::<Asked>().is_some_and(|a| a.0.load(Ordering::Relaxed) == 0))
}

/// A picture of what has gone, of the renderer that drew it.
pub enum Picture {
    Gles(GlesTexture),
    Pixman(PixmanTexture),
}

impl Picture {
    pub(crate) fn size(&self) -> (u32, u32) {
        match self {
            Picture::Gles(t) => (t.width(), t.height()),
            Picture::Pixman(t) => (t.width(), t.height()),
        }
    }

    /// The pixels it holds.
    pub(crate) fn pixels(&self) -> u64 {
        let (w, h) = self.size();
        u64::from(w) * u64::from(h)
    }
}

/// What goes.
#[derive(Clone, Copy)]
pub enum What<'a> {
    Popup {
        surface: &'a WlSurface,
        /// Where it is in the pass's pixels.
        at: Point<i32, Physical>,
        /// Its material's parts and fill as the frame drew them.
        parts: &'a [PxPart],
        fill: Option<Tone>,
    },
    Window {
        window: &'a Window,
        frame: &'a Frame,
        at: Placed,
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
    pub colors: Colors<'a>,
    /// Whether materials are drawn.
    pub material: bool,
    /// The most pixels its picture may have, and the largest side.
    pub room: u64,
    pub max_side: i32,
    /// Whether one of more than `MOVING_MAX` may be kept at half its size.
    pub may_halve: bool,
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
    /// What of it stays out of captures, as it was when it went, with its window's.
    mark: Mark,
    kept: Kept,
}

/// A window that has gone and is still seen.
pub struct GoneWindow {
    /// The screen that showed it: its picture is of that one's pixels, and drawn there alone.
    screen: ScreenId,
    surface: WlSurface,
    /// The window it is drawn right over; none: it is under them all.
    over: Option<u64>,
    /// It is on the way to the dock that this window is on (to_dock.rs), its own or the one it is a dialog of.
    along: Option<u64>,
    /// What of it stays out of captures, as it was when it went.
    mark: Mark,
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
    /// On its way to the dock: each half as large as the one before (`smaller`).
    smaller: Vec<Picture>,
    exit: Exit,
    from: Start,
    since: Instant,
    look: Look,
    /// Where it is on its way to the dock.
    carried: Option<Rect>,
    id: Id,
    commit: CommitCounter,
}

impl Kept {
    fn new(scale: f64, at: Rect, middle: (f64, f64), picture: Picture, (exit, from): (Exit, Start), since: Instant) -> Kept {
        Kept { scale, at, middle, picture, smaller: Vec::new(), exit, from, since, look: exit.look(from, Duration::ZERO), carried: None, id: Id::new(), commit: CommitCounter::default() }
    }

    /// Where it is drawn, in the pass's pixels: `o` the popup's surface there, or the output's corner.
    fn place(&self, o: Point<i32, Physical>, scale: f64) -> Rect {
        self.carried.unwrap_or_else(|| placed(self.at, self.middle, self.look.size, scale / self.scale, o))
    }

    /// As it is on the way of the window `root`. False: that has ended.
    fn look_along(&mut self, ways: &Ways, root: u64) -> bool {
        let Some((at, strength)) = ways.carried(root, self.at, self.scale) else { return false };
        let look = Look { strength, size: 1.0 };
        if (self.carried, self.look) != (Some(at), look) {
            (self.carried, self.look) = (Some(at), look);
            self.commit.increment();
        }
        true
    }

    /// As it is at `now`, or `held` that long after it went. False: it has ended.
    fn look_at(&mut self, now: Instant, held: Option<Duration>) -> bool {
        let look = self.exit.look(self.from, held.unwrap_or_else(|| now.saturating_duration_since(self.since)));
        if look != self.look {
            self.look = look;
            self.commit.increment();
        }
        look.strength >= ENDED
    }

    fn is_halved(&self) -> bool {
        self.picture.pixels() < pixels(self.at)
    }

    fn report(&self, mark: &Mark) -> serde_json::Value {
        let capture: serde_json::Map<_, _> = Capture::ALL.iter().map(|&(c, name)| (name.to_string(), shown(mark, c).report())).collect();
        serde_json::json!({ "strength": self.look.strength, "size": self.look.size, "halved": self.is_halved(), "capture": capture })
    }
}

pub(crate) fn pixels(r: Rect) -> u64 {
    r.size.w.max(0) as u64 * r.size.h.max(0) as u64
}

/// `at` drawn `size` of itself about `middle` (both from the popup's surface, in its picture's
/// pixels), `by` the pass's pixels to one of the picture's, from the surface's pixel `o`. Each
/// edge is rounded alone, so at rest it is the picture's own pixels.
pub(crate) fn placed(at: Rect, middle: (f64, f64), size: f64, by: f64, o: Point<i32, Physical>) -> Rect {
    let edge = |o: i32, v: i64, m: f64| (f64::from(o) + (m + (v as f64 - m) * size) * by).round() as i32;
    let (x, y, w, h) = (i64::from(at.loc.x), i64::from(at.loc.y), i64::from(at.size.w), i64::from(at.size.h));
    let (x0, y0) = (edge(o.x, x, middle.0), edge(o.y, y, middle.1));
    let (x1, y1) = (edge(o.x, x + w, middle.0), edge(o.y, y + h, middle.1));
    Rectangle::new((x0, y0).into(), (x1.saturating_sub(x0).max(0), y1.saturating_sub(y0).max(0)).into())
}

/// What of a pass of `out` pixels is seen of a picture as it shrinks about `middle`: the output
/// enlarged about it, so that no edge the output cut comes into view.
pub(crate) fn reach(out: Size<i32, Physical>, middle: (f64, f64)) -> Rect {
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
    screen: ScreenId,
    id: u64,
    loc: Point<i32, Logical>,
    rest: Point<i32, Physical>,
    scale: f64,
    /// Its frame there, with more than one screen: `Comp::frame_draws` is the last pass's, whichever
    /// screen that was of.
    frame: Option<Frame>,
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

/// The pictures asked of us in the last `KEPT`: when, and the pixels of each one made. They count
/// for that long whatever becomes of what they are of, so that closing a window gives no room back.
#[derive(Default)]
struct Spent(Vec<(Instant, u64)>);

impl Spent {
    /// The pixels left of `all` for one more, which is counted from now on, before anything is done,
    /// so that one that fails is too; None: there were `most` already.
    fn room(&mut self, now: Instant, all: u64, most: usize) -> Option<u64> {
        self.0.retain(|(at, _)| now.saturating_duration_since(*at) < KEPT);
        if self.0.len() >= most {
            return None;
        }
        let room = all.saturating_sub(self.0.iter().map(|(_, n)| n).sum());
        self.0.push((now, 0));
        Some(room)
    }

    /// The last one counted cost `n` pixels.
    fn cost(&mut self, n: u64) {
        if let Some(last) = self.0.last_mut() {
            last.1 = n;
        }
    }
}

/// Those of popups: of the front window's, and of the others'.
#[derive(Default)]
struct PopupsSpent {
    front: Spent,
    behind: Spent,
}

impl PopupsSpent {
    /// `Spent::room`, of an output's `all`.
    fn room(&mut self, now: Instant, all: u64, is_front: bool) -> Option<u64> {
        if is_front { self.front.room(now, all / 4 * 3, PICTURES_FRONT) } else { self.behind.room(now, all / 4, PICTURES_BEHIND) }
    }

    fn cost(&mut self, is_front: bool, n: u64) {
        if is_front { self.front.cost(n) } else { self.behind.cost(n) }
    }
}

/// The popups and the windows leaving, and the protocol's global.
pub struct Leaving {
    _global: GlobalId,
    /// Front to back: what opened from a popup before it, and else the last to go first.
    pub gone: Vec<Gone>,
    /// Each window's front to back, so a submenu before its menu.
    shown: Vec<Shown>,
    spent: PopupsSpent,
    /// The windows, front to back among those over the same one.
    pub windows: Vec<GoneWindow>,
    windows_shown: Vec<ShownWindow>,
    windows_spent: Spent,
    /// The check's: each is drawn as it is this long after it went, and stays so.
    pub(crate) held: Option<Duration>,
    pub stats: Stats,
    pub window_stats: Stats,
}

/// For the control socket's `leaving`, of the popups and of the windows: since start, the pictures
/// made and those that went at once though they would have had one; the popups destroyed with no
/// picture because no frame held them for it (`unshown`: one already gone by dismissal too) or
/// because their app asked for no exit (`unasked`: a menu replaced by another asks for none); why
/// the last of any of these did; and the last picture's making, in ms, and the pixels it counted
/// for (`Spent`).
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
            _global: dh.create_global::<Comp, RougePopupExitManagerV1, _>(2, ExitGlobal),
            gone: Vec::new(),
            shown: Vec::new(),
            spent: PopupsSpent::default(),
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

    /// The pixels that the pictures of the windows leaving hold.
    pub fn windows_pixels(&self) -> u64 {
        self.windows.iter().map(|g| g.kept.picture.pixels()).sum()
    }

    /// Whether one of them is at half its size.
    pub fn has_halved(&self) -> bool {
        self.windows.iter().any(|g| g.kept.is_halved())
    }

    /// Whether a window is leaving on `screen`.
    pub fn has_window_on(&self, screen: ScreenId) -> bool {
        self.windows.iter().any(|g| g.screen == screen)
    }

    /// The picture of the window of `surface`, which has just gone; the part of it that is the window's body
    /// of `size` points, without its shadow; and the scale of its screen.
    pub(crate) fn body_of(&self, surface: &WlSurface, size: Size<i32, Logical>) -> Option<(&Picture, Rectangle<f64, BufferCoords>, f64)> {
        let kept = &self.windows.iter().find(|g| g.surface == *surface)?.kept;
        let (w, h) = (f64::from(size.w) * kept.scale, f64::from(size.h) * kept.scale);
        let body = Rectangle::<f64, Physical>::new((kept.middle.0 - w / 2.0, kept.middle.1 - h / 2.0).into(), (w, h).into());
        let part = body.intersection(kept.at.to_f64()).filter(|r| r.size.w >= 1.0 && r.size.h >= 1.0)?;
        // (One at half its size has half as many pixels a side.)
        let per = f64::from(kept.picture.size().0) / f64::from(kept.at.size.w);
        let from = part.loc - kept.at.loc.to_f64();
        Some((&kept.picture, Rectangle::new((from.x * per, from.y * per).into(), (part.size.w * per, part.size.h * per).into()), kept.scale))
    }

    /// The screen that the window is leaving on, whole until now, and its middle in the last frame, in points.
    pub fn whole_on(&self, w: &Window) -> Option<(ScreenId, (f64, f64))> {
        let surface = w.toplevel()?.wl_surface();
        let g = self.windows.iter().find(|g| g.surface == *surface && g.kept.from.strength >= 1.0)?;
        Some((g.screen, (g.kept.middle.0 / g.kept.scale, g.kept.middle.1 / g.kept.scale)))
    }

    /// The window that is leaving is on the way of the window `root`. `smaller` makes the smaller ones of its
    /// picture.
    pub fn goes_along(&mut self, w: &Window, root: u64, mut smaller: impl FnMut(&Picture) -> Vec<Picture>) {
        let Some(surface) = w.toplevel().map(|t| t.wl_surface()) else { return };
        for g in self.windows.iter_mut().filter(|g| g.surface == *surface) {
            g.along = Some(root);
            g.kept.smaller = smaller(&g.kept.picture);
        }
    }

    /// The window of `surface` is shown again: what is still seen of it as it was ends.
    pub fn is_back(&mut self, surface: &WlSurface) {
        self.windows.retain(|g| g.surface != *surface);
    }

    /// Where the pictures of the popups of `root`'s window that are leaving lie, in points from
    /// its surfaces' origin.
    pub fn places<'a>(&'a self, root: &'a WlSurface) -> impl Iterator<Item = Rectangle<i32, Logical>> + 'a {
        self.gone.iter().filter(move |g| g.root == *root).map(|g| {
            let (at, scale) = (g.kept.at, g.kept.scale);
            let points = |v: i32| (f64::from(v) / scale).floor() as i32;
            let span = |v: i32| ((f64::from(v) / scale).ceil() as i32).saturating_add(1);
            Rectangle::new((g.from.x.saturating_add(points(at.loc.x)), g.from.y.saturating_add(points(at.loc.y))).into(), (span(at.size.w), span(at.size.h)).into())
        })
    }

    /// No window is leaving on `screen` any more.
    pub fn windows_end(&mut self, screen: ScreenId) {
        self.windows.retain(|g| g.screen != screen);
    }

    /// The screen is locked (lock.rs): none is seen any more, now or after it.
    pub fn forget(&mut self) {
        self.gone.clear();
        self.shown.clear();
        self.windows.clear();
        self.windows_shown.clear();
    }

    /// Each as it is now, and those that have ended let go.
    fn look_now(&mut self, ways: &Ways) {
        let (now, held) = (Instant::now(), self.held);
        self.gone.retain_mut(|g| g.kept.look_at(now, held) && g.root.alive());
        self.windows.retain_mut(|g| match g.along {
            Some(root) => g.kept.look_along(ways, root),
            None => g.kept.look_at(now, held),
        });
    }

    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "stats": self.stats,
            "pixels": self.gone.iter().map(|g| pixels(g.kept.at)).sum::<u64>(),
            "leaving": self.gone.iter().map(|g| g.kept.report(&g.mark)).collect::<Vec<_>>(),
            "window_stats": self.window_stats,
            "window_pixels": self.windows_pixels(),
            "windows": self.windows.iter().map(|g| g.kept.report(&g.mark)).collect::<Vec<_>>(),
        })
    }
}

impl Leaving {
    /// What the screen that goes showed can leave no picture behind.
    pub fn screen_goes(&mut self, screen: ScreenId) {
        self.shown.retain(|s| s.screen != screen);
        self.gone.retain(|g| g.screen != screen);
        self.windows_shown.retain(|s| s.screen != screen);
        self.windows_end(screen);
    }
}

impl Comp {
    /// After each frame: the windows and the popups it showed, and where. Only these can leave.
    pub fn leaving_shown(&mut self, screen: ScreenId) {
        let scale = self.draw_scale(screen);
        let output = &self.screens[screen].output;
        let area = self.space.output_geometry(output).unwrap_or_default();
        let front = self.keyboard_window().ok().flatten();
        // (While its row moves, no window was seen at its place.)
        let is_moving = self.screens[screen].row.is_moving();
        let mut shown: Vec<Shown> = Vec::new();
        let mut windows: Vec<ShownWindow> = Vec::new();
        for w in self.windows_shown(screen) {
            let Some(root) = w.toplevel().map(|t| t.wl_surface()) else { continue };
            // On two screens, it is of the one that shows most of it: a popup as well.
            if !is_moving
                && let Some(loc) = self.space.element_location(w)
                && with_states(root, |s| surface_primary_scanout_output(root, s)).is_some_and(|o| o == *output)
            {
                let id = win_id(w);
                let frame = if self.screens.is_one() { None } else { self.frame_draws.get(&id).cloned() };
                windows.push(ShownWindow { screen, id, loc, rest: self.space.rest(w, scale), scale, frame });
            }
            if crate::app_scale::of_window(w) != 1.0 {
                continue;
            }
            let popups: Vec<_> = PopupManager::popups_for_surface(root).collect();
            let Some(loc) = self.space.element_location(w).filter(|_| !popups.is_empty()) else { continue };
            // Its window's surface in the scene (render.rs, `content` and `window_framed`).
            let offset = self.frame_draws.get(&win_id(w)).map(|f| f.offset).unwrap_or_default();
            let corner = crate::shape::sane_rect(w.geometry()).loc;
            let base = Placed::new(loc + offset, corner, area.loc, scale, 1.0, self.space.rest(w, scale)).surfaces;
            for (kind, offset) in popups {
                let from = popup_from(w, &kind, offset);
                let PopupKind::Xdg(popup) = kind else { continue };
                let surface = popup.wl_surface();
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
        // frame since: so a popup is in the list once, and leaves once. A window too.
        self.leaving.shown.retain(|s| s.screen != screen && !shown.iter().any(|n| n.popup.xdg_popup().id() == s.popup.xdg_popup().id()));
        self.leaving.shown.append(&mut shown);
        self.leaving.windows_shown.retain(|s| s.screen != screen && !windows.iter().any(|n| n.id == s.id));
        self.leaving.windows_shown.append(&mut windows);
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
        self.leaving.look_now(&self.ways);
        let front = hand_on(self.leaving.gone.iter_mut().map(|g| &mut g.parent), s.popup.wl_surface(), &s.parent);
        let Some(exit) = asked(s.popup.wl_surface()) else {
            let why = "its app asked for no exit";
            tracing::debug!("a popup goes with no picture: {why}");
            self.leaving.stats.unasked += 1;
            self.leaving.stats.why = Some(why.into());
            return;
        };
        let kept = self.keep(s, if self.reduced_motion { Exit::Fade } else { exit });
        if let Some(gone) = self.leaving.stats.count("a popup", t0, kept) {
            self.leaving.gone.insert(front, gone);
            self.let_go_later(KEPT);
        }
    }

    /// Frames let a picture go as it ends; this does when none comes for it (its window unmapped or
    /// out of sight, its client gone), so that none is held on.
    pub(crate) fn let_go_later(&mut self, after: Duration) {
        let ended = Timer::from_duration(after);
        if let Err(e) = self.handle.insert_source(ended, |_, _, state: &mut Comp| {
            state.ways.end_late();
            state.leaving.look_now(&state.ways);
            TimeoutAction::Drop
        }) {
            tracing::warn!("a picture of what has gone goes with the next frame: no timer: {e}");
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
        let colors = Colors { tint: self.tint, ground: self.wallpaper.ground(out, scale), is_offered: self.material_global.drawn };
        let last = Last { what: What::Popup { surface, at, parts: &parts, fill }, scale, out, colors, material, room, max_side: self.max_texture, may_halve: false };
        let (picture, place) = self.backend.keep(screen, &last)?;
        let cost = pixels(place).max(behind);
        self.leaving.spent.cost(is_front, cost);
        self.leaving.stats.last_cost = cost;
        let place = Rectangle::new((place.loc.x.saturating_sub(at.x), place.loc.y.saturating_sub(at.y)).into(), place.size);
        // The middle of the popup's window geometry, so without the room of a shadow; kept inside
        // the picture, since the geometry is the client's to name.
        let geo = crate::shape::sane_rect(PopupKind::Xdg(popup.clone()).geometry());
        let mid = |g: i32, gs: i32, p: i32, ps: i32| {
            let (p, end) = (f64::from(p), f64::from(p) + f64::from(ps));
            if geo.is_empty() { (p + end) / 2.0 } else { ((f64::from(g) + f64::from(gs) / 2.0) * scale).clamp(p, end) }
        };
        let middle = (mid(geo.loc.x, geo.size.w, place.loc.x, place.size.w), mid(geo.loc.y, geo.size.h, place.loc.y, place.size.h));
        // Its own mark, and whether its window is hidden.
        let window = self.window_for_surface(&root);
        let corner = window.as_ref().map(|w| crate::shape::sane_rect(w.geometry()).loc).unwrap_or_default();
        let mut mark = crate::capture::mark_of_popup(surface, from - corner);
        mark.is_whole = window.is_some_and(|w| crate::capture::is_hidden_whole(&w));
        Ok(Gone { screen, root, parent, from, mark, kept: Kept::new(scale, place, middle, picture, (exit, AT_REST), now) })
    }

    /// A shown window is about to go, by `watch` or as its toplevel is destroyed: still among the
    /// windows, its popups still its own.
    pub fn window_leaves(&mut self, w: &Window) {
        self.window_goes(w, false);
    }

    /// `window_leaves` for one that is minimized: its picture has also what of it is past the screen's edge, for
    /// it goes to the dock.
    pub fn window_is_put_away(&mut self, w: &Window) {
        self.window_goes(w, true);
    }

    fn window_goes(&mut self, w: &Window, is_whole: bool) {
        let (Some(root), true) = (w.toplevel().map(|t| t.wl_surface()), self.space.element_location(w).is_some()) else { return };
        let (t0, id) = (Instant::now(), win_id(w));
        self.leaving.look_now(&self.ways);
        let screen = self.leaving.windows_shown.iter().find(|s| s.id == id).map(|s| s.screen);
        let from = self.entering.take(id).unwrap_or(AT_REST);
        let kept = self.keep_window(w, id, from, is_whole);
        // Its picture has its popups, those leaving too: what is hidden of them stays hidden.
        let mut of_gone = Mark::default();
        self.leaving.gone.iter().filter(|g| g.root == *root).for_each(|g| of_gone.add(&g.mark));
        // Its popups are in its picture, or go at once with it.
        self.leaving.gone.retain(|g| g.root != *root);
        self.leaving.shown.retain(|s| s.root != *root);
        self.leaving.windows_shown.retain(|s| s.id != id);
        // (Of the windows of its screen's passes: it is drawn among those.)
        let below = self.windows_shown(screen.unwrap_or_else(|| self.window_screen(w))).take_while(|b| *b != w).last().map(win_id);
        let at = move_down(&mut self.leaving.windows, |g| &mut g.over, id, below);
        if let Some(kept) = self.leaving.window_stats.count("a window", t0, kept)
            && let Some(screen) = screen
        {
            let mut mark = self.capture_mark(w);
            mark.add(&of_gone);
            self.leaving.windows.insert(at, GoneWindow { screen, surface: root.clone(), over: below, along: None, mark, kept });
            self.let_go_later(KEPT);
        }
    }

    fn keep_window(&mut self, w: &Window, id: u64, from: Start, is_whole: bool) -> Result<Kept, String> {
        let (Some(tl), Some(now_at)) = (w.toplevel(), self.space.element_location(w)) else { return Err("it is not shown".into()) };
        if !tl.wl_surface().alive() {
            return Err("its app is gone".into());
        }
        if self.screens[self.window_screen(w)].row.is_moving() {
            return Err("its screen's desktops move".into());
        }
        let Some(ShownWindow { screen, loc, rest, scale, frame, .. }) = self.leaving.windows_shown.iter().find(|s| s.id == id) else {
            return Err("the last frame did not show it".into());
        };
        let (screen, loc, rest, scale) = (*screen, *loc, *rest, *scale);
        if !self.backend.is_active() || scale != self.draw_scale(screen) {
            return Err("the screen is not as it was".into());
        }
        let Some(area) = self.space.output_geometry(&self.screens[screen].output) else {
            return Err("its screen is gone".into());
        };
        if matches!(crate::mode::mode_of(w), crate::mode::Mode::Fullscreen { .. }) {
            return Err("it is full screen".into());
        }
        let out: Size<i32, Physical> = area.size.to_physical_precise_round(scale);
        let middle = self.middle_of(w, now_at, loc, area.loc, scale);
        let mut within = reach(out, middle);
        if is_whole {
            let body = self.frame_rect(w).map_or_else(|| crate::shape::geometry(w).size, |r| r.size).to_f64().to_physical(scale);
            let round = 2.0 * f64::from(crate::frames::SHADOW_REACH_MAX) * scale;
            let (w, h) = (body.w + round, body.h + round);
            let whole = Rectangle::<f64, Physical>::new((middle.0 - w / 2.0, middle.1 - h / 2.0).into(), (w, h).into()).to_i32_round();
            if pixels(whole) <= 2 * pixels(Rectangle::from_size(out)) {
                within = merge(within, whole);
            }
        }
        let now = Instant::now();
        let Some(room) = self.leaving.windows_spent.room(now, pixels(within), WINDOWS_MAX) else {
            return Err("as many as may be were made just now".into());
        };
        let room = if self.backend.is_pixman() { room.min(MOVING_MAX.saturating_sub(self.entering.pixels() + self.leaving.windows_pixels())) } else { room };
        let bare = Frame::default();
        let frame = frame.as_ref().or_else(|| self.frame_draws.get(&id)).unwrap_or(&bare);
        // As render.rs's `content` places it.
        let at = Placed::new(loc + frame.offset, crate::shape::sane_rect(w.geometry()).loc, area.loc, scale, crate::app_scale::of_window(w), rest);
        let what = What::Window { window: w, frame, at, gone: &self.leaving.gone, within };
        let material = self.material_global.drawn || self.material_global.off_for_failure;
        let may_halve = self.backend.is_pixman() && !self.entering.has_halved() && !self.leaving.has_halved();
        let colors = Colors { tint: self.tint, ground: self.wallpaper.ground(out, scale), is_offered: self.material_global.drawn };
        let last = Last { what, scale, out, colors, material, room, max_side: self.max_texture, may_halve };
        let (picture, place) = self.backend.keep(screen, &last)?;
        let cost = picture.pixels();
        self.leaving.windows_spent.cost(cost);
        self.leaving.window_stats.last_cost = cost;
        let exit = if self.reduced_motion { Exit::Fade } else { Exit::Standard };
        Ok(Kept::new(scale, place, middle, picture, (exit, from), now))
    }

    /// The middle of a window: its frame's, or its content's. In the pixels of a pass at `scale` of
    /// the screen at `o`, `was` its place then and `now` the space's.
    pub(crate) fn middle_of(&self, w: &Window, now: Point<i32, Logical>, was: Point<i32, Logical>, o: Point<i32, Logical>, scale: f64) -> (f64, f64) {
        let body = self.frame_rect(w).unwrap_or_else(|| Rectangle::new(now, crate::shape::geometry(w).size));
        let mid = |at: i32, size: i32, now: i32, was: i32, o: i32| (f64::from(at) + f64::from(size) / 2.0 - f64::from(now) + f64::from(was) - f64::from(o)) * scale;
        (mid(body.loc.x, body.size.w, now.x, was.x, o.x), mid(body.loc.y, body.size.h, now.y, was.y, o.y))
    }

    /// Before each frame: the popups dismissed since the last leave, and each leaving is as it is
    /// now. A window's picture is of its screen as it was: at another scale it ends.
    pub fn leaving_prepare(&mut self) {
        self.popups_dismissed();
        self.leaving.look_now(&self.ways);
        let mut windows = std::mem::take(&mut self.leaving.windows);
        windows.retain(|g| g.kept.scale == self.draw_scale(g.screen));
        self.leaving.windows = windows;
    }

    /// Whether `screen`'s next frame differs from this one for what is leaving.
    pub fn leaves_on(&self, screen: ScreenId) -> bool {
        let has_popup = |w: &Window| w.toplevel().is_some_and(|t| self.leaving.places(t.wl_surface()).next().is_some());
        self.leaving.runs() && (self.leaving.has_window_on(screen) || self.windows_shown(screen).any(has_popup))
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

/// The windows leaving in a pass (`of_screen`: of which screen, with more than one), of those over a
/// window (its number) or under them all that `here` accepts, front to back.
pub fn draw_windows<R>(r: &mut R, out: &mut Vec<OutElem<R>>, gone: &[GoneWindow], of_screen: Option<ScreenId>, scale: f64, here: impl Fn(Option<u64>) -> bool)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    for g in gone.iter().filter(|g| of_screen.is_none_or(|s| s == g.screen) && g.along.is_none() && here(g.over)) {
        push(r, out, &g.kept, Point::default(), scale);
    }
}

/// The windows on their way to the dock in a pass, front to back.
pub fn draw_along<R>(r: &mut R, out: &mut Vec<OutElem<R>>, gone: &[GoneWindow], of_screen: Option<ScreenId>, scale: f64)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    for g in gone.iter().filter(|g| of_screen.is_none_or(|s| s == g.screen) && g.along.is_some()) {
        push(r, out, &g.kept, Point::default(), scale);
    }
}

/// Whether a picture of that size has as many pixels each way as are drawn of it.
pub(crate) fn holds((w, h): (u32, u32), drawn: Size<i32, Physical>) -> bool {
    i64::from(w) >= i64::from(drawn.w) && i64::from(h) >= i64::from(drawn.h)
}

fn push<R>(r: &mut R, out: &mut Vec<OutElem<R>>, kept: &Kept, o: Point<i32, Physical>, scale: f64)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let place = kept.place(o, scale);
    // The smallest that is large enough: fewer pixels to read, and none of them left out.
    let all = std::iter::once(&kept.picture).chain(&kept.smaller);
    let picture = all.take_while(|p| holds(p.size(), place.size)).last().unwrap_or(&kept.picture);
    if let Some(tex) = R::kept(picture) {
        out.push(OutElems::Leaving(LeavingElement::new(r.context_id(), tex.clone(), kept.id.clone(), kept.commit, kept.look.strength, place)));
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

/// What leaves, in the scene, or a window that enters: its picture, on the pixels it is given.
pub struct LeavingElement<T: Texture> {
    inner: TextureRenderElement<T>,
    /// The texture `inner` draws.
    tex: T,
    geo: Rect,
    commit: CommitCounter,
}

impl<T: Texture + Clone> LeavingElement<T> {
    pub(crate) fn new(context: ContextId<T>, tex: T, id: Id, commit: CommitCounter, strength: f64, geo: Rect) -> LeavingElement<T> {
        LeavingElement { inner: at_strength(id, context, tex.clone(), strength as f32), tex, geo, commit }
    }
}

impl<T: Texture> LeavingElement<T> {
    /// Whether its picture is at half its size (`halved`), and so to be enlarged.
    fn is_halved(&self) -> bool {
        2 * u64::from(self.tex.width()) * u64::from(self.tex.height()) < pixels(self.geo)
    }
}

fn at_strength<T: Texture>(id: Id, context: ContextId<T>, tex: T, strength: f32) -> TextureRenderElement<T> {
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
    /// At its size of the moment, so that the pass has only to fade it; or, one at half its size, faded on
    /// its own few pixels, so that the pass has only to enlarge it.
    fn step(&mut self, r: &mut PixmanRenderer) -> Result<(), String> {
        let (src, mut size) = (self.inner.src(), self.geo.size);
        if src.size == (f64::from(size.w), f64::from(size.h)).into() {
            return Ok(());
        }
        let (mut now, mut after) = (1.0, self.inner.alpha());
        if self.is_halved() {
            size = (self.tex.width() as i32, self.tex.height() as i32).into();
            (now, after) = (after, now);
        }
        r.upscale_filter(TextureFilter::Linear).map_err(|e| format!("{e:?}"))?;
        let mut image = Offscreen::<pixman::Image<'static, 'static>>::create_buffer(r, PIXMAN_ORDER, (size.w, size.h).into()).map_err(|e| format!("{e:?}"))?;
        {
            let mut target = r.bind(&mut image).map_err(|e| format!("{e:?}"))?;
            let mut frame = r.render(&mut target, size, Transform::Normal).map_err(|e| format!("{e:?}"))?;
            let whole = Rectangle::from_size(size);
            frame.render_texture_from_to(&self.tex, src, whole, &[whole], &[], Transform::Normal, now).map_err(|e| format!("{e:?}"))?;
            let _ = frame.finish().map_err(|e| format!("{e:?}"))?;
        }
        self.tex = PixmanTexture::from(image);
        self.inner = at_strength(self.inner.id().clone(), r.context_id(), self.tex.clone(), after);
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
    R: Renderer<TextureId = T> + MaterialDraw,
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
        // (pixman has the one filter, for what is made smaller too: a picture in the dock, pictures.rs.)
        let is_smooth = (i64::from(self.tex.width()), i64::from(self.tex.height())) != (i64::from(self.geo.size.w), i64::from(self.geo.size.h));
        if is_smooth {
            R::enlarge_smoothly(frame, true)?;
        }
        let drawn = RenderElement::<R>::draw(&self.inner, frame, src, dst, damage, opaque_regions, cache);
        if is_smooth {
            R::enlarge_smoothly(frame, false)?;
        }
        drawn
    }
}

/// What the last frame drew of it, front to back, each material with the blur it had, the box of it, and
/// whether its picture is to be `halved`.
fn parts<R>(r: &mut R, last: &Last<'_>, blur: &Cache<R::TextureId>) -> Result<(Vec<OutElem<R>>, Rect, bool), String>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let mut out: Vec<OutElem<R>> = Vec::new();
    let mut within = None;
    match last.what {
        What::Popup { surface, at, .. } => {
            let app = App::of(surface);
            out.extend(render_elements_from_surface_tree(r, surface, at, last.scale, 1.0, Kind::Unspecified).into_iter().map(|e| OutElems::Surface(Counted::new(app, e))));
        }
        What::Window { window, frame, at, gone, within: w } => {
            let around = Around { material: last.material, colors: last.colors, is_grabbed: false, is_focused: false, gone, cost: None };
            window_framed(r, &mut out, window, frame, &at, last.scale, &around);
            within = Some(w);
        }
    }
    let boxes = out.iter().map(|e| e.geometry(Scale::from(last.scale)));
    let region = match within {
        // (Each on its own: a surface may be placed as far as its client likes.)
        Some(w) => boxes.filter_map(|b| b.intersection(w)).reduce(merge),
        None => boxes.reduce(merge),
    };
    let mut region = region.filter(|r| !r.is_empty()).ok_or("it has no picture")?;
    let is_halved = last.may_halve && pixels(region) > MOVING_MAX;
    if is_halved {
        region = even(region);
    }
    if region.size.w > last.max_side || region.size.h > last.max_side || pixels(region) / if is_halved { 4 } else { 1 } > last.room {
        return Err(format!("its picture of {} by {} pixels is past the bounds", region.size.w, region.size.h));
    }
    if let What::Popup { surface, parts, fill, .. } = last.what {
        out.extend(FillElement::new(surface, fill, parts.to_vec(), None, &last.colors).map(OutElems::Fill));
        if last.material {
            out.extend(MaterialElement::new(surface, parts.to_vec(), None).map(OutElems::Material));
        }
    }
    out.retain_mut(|e| if let OutElems::Material(m) = e { blur.as_drawn(m, last.scale, last.out) } else { true });
    Ok((out, region, is_halved))
}

/// `region` with sides that have a half.
pub(crate) fn even(region: Rect) -> Rect {
    Rectangle::new(region.loc, (region.size.w + region.size.w % 2, region.size.h + region.size.h % 2).into())
}

/// A picture of `region` (`even`) at half its size, each of its pixels the middle of four. `draw` draws a
/// part of the region, over nothing: it is asked for a band after the other, so that the whole is never
/// held at its full size.
pub(crate) fn halved(
    r: &mut PixmanRenderer,
    region: Rect,
    mut draw: impl FnMut(&mut PixmanRenderer, &mut pixman::Image<'static, 'static>, Rect) -> Result<(), String>,
) -> Result<PixmanTexture, String> {
    let (w, h) = (region.size.w, region.size.h);
    let mut image = image_of(r, (w / 2, h / 2).into())?;
    let most = (BAND / w / 2 * 2).max(2);
    for y in (0..h).step_by(most as usize) {
        let band = Rectangle::new((region.loc.x, region.loc.y.saturating_add(y)).into(), (w, most.min(h - y)).into());
        let mut full = image_of(r, band.size)?;
        draw(r, &mut full, band)?;
        // Not by the renderer: it has one filter, and the next band is to be drawn with the pass's.
        full.set_transform(pixman::Transform::new([[2, 0, 0], [0, 2, 0], [0, 0, 1]])).map_err(|e| format!("{e:?}"))?;
        full.set_filter(pixman::Filter::Bilinear, &[]).map_err(|e| format!("{e:?}"))?;
        image.composite32(pixman::Operation::Src, &full, None, (0, 0), (0, 0), (0, y / 2), (w / 2, band.size.h / 2));
    }
    Ok(PixmanTexture::from(image))
}

/// A picture of `size` with nothing in it yet.
pub(crate) fn image_of(r: &mut PixmanRenderer, size: Size<i32, Physical>) -> Result<pixman::Image<'static, 'static>, String> {
    Offscreen::<pixman::Image<'static, 'static>>::create_buffer(r, PIXMAN_ORDER, (size.w, size.h).into()).map_err(|e| format!("{e:?}"))
}

/// Nothing: what a picture has where nothing of it is drawn.
pub(crate) const CLEAR: [f32; 4] = [0.0; 4];

/// The picture of what goes as the last frame drew it, and its place in the pass's pixels.
pub fn keep_gles(r: &mut GlesRenderer, last: &Last<'_>, blur: &Cache<GlesTexture>) -> Result<(Picture, Rect), String> {
    let (mut elems, region, _) = parts(r, last, blur)?;
    let cuts = crate::blur::programs(r);
    let mut fills = crate::fill::Cache::as_drawn(&elems);
    crate::fill::prepass_gles(r, &mut elems, last.scale, last.out, &mut fills, cuts);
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
    let (mut elems, region, is_halved) = parts(r, last, blur)?;
    let mut fills = crate::fill::Cache::as_drawn(&elems);
    crate::fill::prepass_pixman(r, &mut elems, last.scale, last.out, &mut fills);
    share(&mut elems, last.scale);
    let draw = |r: &mut PixmanRenderer, image: &mut pixman::Image<'static, 'static>, region: Rect| {
        let mut target = r.bind(image).map_err(|e| format!("{e:?}"))?;
        draw_onto::<PixmanRenderer>(r, &mut target, &elems, region, last.scale, CLEAR).map(|_| ())
    };
    let tex = if is_halved {
        halved(r, region, draw)?
    } else {
        let mut image = image_of(r, region.size)?;
        draw(r, &mut image, region)?;
        PixmanTexture::from(image)
    };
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
            assert_eq!(exit.look(AT_REST, Duration::ZERO), Look { strength: 1.0, size: 1.0 });
            let looks: Vec<Look> = (0..=250).map(|ms| exit.look(AT_REST, Duration::from_millis(ms))).collect();
            assert!(looks.windows(2).all(|w| w[1].strength <= w[0].strength && w[1].size <= w[0].size), "{exit:?} turns back");
            assert!(looks.iter().all(|l| l.size >= least));
            assert!(looks[250].strength < ENDED, "{exit:?} has not ended: {:?}", looks[250]);
        }
        // The renderer's spring of the same numbers: half way in 53 ms, nine tenths in 124.
        assert!((Exit::Standard.look(AT_REST, Duration::from_millis(53)).strength - 0.5).abs() < 0.01);
        assert!((Exit::Standard.look(AT_REST, Duration::from_millis(124)).strength - 0.1).abs() < 0.01);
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
        let mut s = PopupsSpent::default();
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
            assert!(exit.look(AT_REST, KEPT).strength < ENDED);
        }
    }

    #[test]
    fn one_still_on_its_way_in_goes_from_there() {
        // As entering.rs has it, `ms` after its first frame.
        let w = TAU / 0.25;
        for ms in (0..320).step_by(10) {
            let t = f64::from(ms) / 1000.0;
            let from = Start { strength: 1.0 - (1.0 + w * t) * (-w * t).exp(), speed: w * w * t * (-w * t).exp() };
            let at = |us| Exit::Standard.look(from, Duration::from_micros(us));
            assert!((at(0).strength - from.strength).abs() < 1e-9 && (at(0).size - (SIZE + (1.0 - SIZE) * from.strength)).abs() < 1e-9);
            assert!(((at(10).strength - at(0).strength) / 1e-5 - from.speed).abs() < 0.2, "{ms}: at the speed it had");
            assert!((0..=250).all(|ms| at(ms * 1000).strength <= 1.0));
            for exit in [Exit::Standard, Exit::Fade] {
                assert!(exit.look(from, KEPT).strength < ENDED, "{ms}: ended in time");
            }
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

    /// Each band is drawn with the filter that the pass has, the second as the first.
    #[test]
    fn a_picture_at_half_its_size_is_the_same_in_each_band() {
        use smithay::backend::renderer::ExportMem;
        let mut r = PixmanRenderer::new().unwrap();
        r.upscale_filter(TextureFilter::Nearest).unwrap();
        // Two pixels by two, each made four by four: two by two in the picture.
        let (o, w) = ([0u8, 0, 0, 255], [255u8; 4]);
        let four = r.import_memory(&[o, w, w, o].concat(), Fourcc::Abgr8888, (2, 2).into(), false).unwrap();
        let region = Rect::new((-7, 5).into(), (1024, 2048).into());
        let mut bands = Vec::new();
        let tex = halved(&mut r, region, |r, image, band| {
            bands.push(band.loc.y - region.loc.y);
            let mut target = r.bind(image).unwrap();
            let mut frame = r.render(&mut target, band.size, Transform::Normal).unwrap();
            let to = Rect::from_size((8, 8).into());
            frame.render_texture_from_to(&four, Rectangle::from_size((2.0, 2.0).into()), to, &[to], &[], Transform::Normal, 1.0).unwrap();
            let _ = frame.finish().unwrap();
            Ok(())
        });
        let tex = tex.unwrap();
        assert_eq!((tex.width(), tex.height()), (512, 1024));
        assert_eq!(bands, [0, 1024]);
        let map = r.copy_texture(&tex, Rectangle::from_size((512, 1024).into()), Fourcc::Abgr8888).unwrap();
        let px = r.map_texture(&map).unwrap();
        for band in bands {
            for (x, y) in (0..4).flat_map(|y| (0..4).map(move |x| (x, y))) {
                let at = (((band / 2 + y) * 512 + x) * 4) as usize;
                assert_eq!(px[at..at + 4], if x / 2 == y / 2 { o } else { w }, "at {x},{y} of the band at {band}");
            }
        }
    }
}
