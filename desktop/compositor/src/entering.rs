//! A window that opens fades in as it grows to its size (T1116; docs/proposals/window-motion.md):
//! the desktop's own, for any app, first shown or shown again.
//!
//! - **The motion** is the standard entrance (D229, kit/design/motion.md): a spring with no bounce of
//!   `DURATION`, from nothing and `SIZE` of the window about its middle; with reduced motion, a fade
//!   in place. leaving.rs has the way out.
//! - **The picture.** The window's parts are made for the pass as those of any window, at rest, and
//!   its material blurred for that place. Then they are drawn into one picture (`gather`), which
//!   takes their place in the pass, faded and sized. So parts that overlap fade as one, and the blur
//!   is made once, not at each step. The picture is drawn again only when one of its parts changed.
//! - **Only drawing.** For the keyboard, the pointer and its app the window is open, at its place,
//!   from its first picture; its surfaces count as shown (`gather` gives their states).
//! - **When.** From the first frame that has it, which is drawn one refresh along the way: no frame
//!   shows nothing of it. The clock is the time's alone, so a slow frame skips part of the way.
//! - **At once**: a full-screen window, one under a full-screen window, one that comes while the
//!   screen is locked, and what is past the bounds: `WINDOWS_MAX`, together of two outputs' pixels,
//!   on pixman of `MOVING_MAX` with those leaving, where a large one has its picture at half its size
//!   (leaving.rs).
//! - **While a screen's desktops move** (row.rs), none of its windows enters or leaves: a desktop is
//!   one picture then. Those on their way as the row begins are at their end at once
//!   (`windows_stand`), and one that opens or closes during it does so with the next frame.
//! - **Closed on the way**, it leaves from where it is, at the speed it has (`Entering::take`).
//! - **A blur in front of it** (another window's material, a menu's) shows it as it will be at rest,
//!   from its first frame: what is behind a blur is read before the picture is made.
//! - **Off in the headless backend**, but for the check that asks for it: a picture taken just after
//!   a window opened is then of the window.

use std::{
    cell::{Cell, RefCell},
    f64::consts::TAU,
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Bind, ImportAll, ImportMem, Offscreen, Renderer, Texture,
            element::{Element, Id, RenderElementStates},
            gles::{GlesRenderer, GlesTexture},
            pixman::{PixmanRenderer, PixmanTexture},
            utils::CommitCounter,
        },
    },
    desktop::Window,
    reexports::pixman,
    utils::{Physical, Point, Scale, Size},
};

use crate::blur::{MaterialDraw, draw_onto, merge};
use crate::card_times::Step;
use crate::leaving::{CLEAR, ENDED, LeavingElement, Look, MOVING_MAX, PIXMAN_ORDER, Rect, SIZE, Start, even, halved, holds, pixels, placed, reach};
use crate::pictures::{half_gles, half_pixman};
use crate::render::{OutElem, OutElems, RoundDraw, SceneInput};
use crate::screens::ScreenId;
use crate::state::{Comp, win_id};

/// The spring's period, in seconds (`motion-appear`).
const DURATION: f64 = 0.25;
/// The fade with reduced motion, in seconds.
const REDUCED: f64 = 0.15;
/// The most windows entering at a time.
const WINDOWS_MAX: usize = 4;

/// How a window is `t` after its first frame: its look, and how fast its share grows, a second.
fn look(t: Duration, is_reduced: bool) -> (Look, f64) {
    let t = t.as_secs_f64();
    if is_reduced {
        let u = (t / REDUCED).min(1.0);
        return (Look { strength: u * u * (3.0 - 2.0 * u), size: 1.0 }, 0.0);
    }
    let w = TAU / DURATION;
    let end = (-w * t).exp();
    let there = 1.0 - (1.0 + w * t) * end;
    (Look { strength: there, size: SIZE + (1.0 - SIZE) * there }, w * w * t * end)
}

/// A window on its way in.
struct Enter {
    id: u64,
    /// None: no frame has had it.
    since: Option<Instant>,
    look: Look,
    speed: f64,
    /// Its middle, in points from the corner of the screen whose pass is made.
    middle: (f64, f64),
    /// What it counts for in the bounds.
    pixels: u64,
    /// Its picture is at half its size (leaving.rs, `halved`).
    is_halved: bool,
    /// It comes on the way from the dock that this window is on (to_dock.rs), its own or the one it is a dialog of.
    along: Option<u64>,
}

/// Where a pass has the parts of a window that enters: from one of its elements up to another.
struct Span {
    id: u64,
    from: usize,
    to: usize,
}

/// The windows entering.
#[derive(Default)]
pub struct Entering {
    /// Whether windows enter at all (main.rs).
    pub is_on: bool,
    windows: Vec<Enter>,
    /// The pass's, front to back.
    spans: RefCell<Vec<Span>>,
    /// Where the pass has what is on its way to the dock or from it.
    front: Cell<Option<usize>>,
    /// The check's: each is drawn as it is this long after its first frame, and stays so.
    pub(crate) held: Option<Duration>,
    stats: Stats,
}

/// For the control socket's `entering`: since start, the windows that entered and those that came
/// at once, with why the last did.
#[derive(Default, Clone, serde::Serialize)]
struct Stats {
    entered: u64,
    at_once: u64,
    why: Option<String>,
}

impl Entering {
    /// Whether the next frame differs from this one for the window.
    pub(crate) fn runs(&self, id: u64) -> bool {
        self.held.is_none() && self.windows.iter().any(|e| e.id == id)
    }

    /// The window goes: how it is now, if it was on its way in.
    pub fn take(&mut self, id: u64) -> Option<Start> {
        let i = self.windows.iter().position(|e| e.id == id)?;
        let e = self.windows.remove(i);
        Some(Start { strength: e.look.strength, speed: e.speed })
    }

    /// The pixels of the windows entering.
    pub fn pixels(&self) -> u64 {
        self.windows.iter().map(|e| e.pixels).sum()
    }

    /// Whether the picture of one is at half its size.
    pub fn has_halved(&self) -> bool {
        self.windows.iter().any(|e| e.is_halved)
    }

    /// The screen is locked (lock.rs): each is where it goes when it is seen again.
    pub fn forget(&mut self) {
        self.windows.clear();
    }

    /// A pass's elements begin.
    pub fn begin(&self) {
        self.spans.borrow_mut().clear();
        self.front.set(None);
    }

    /// What is on its way to the dock or from it belongs before the pass's element `at`: the first word counts.
    /// Whether this was it.
    pub fn is_front(&self, at: usize) -> bool {
        let is_first = self.front.get().is_none();
        if is_first {
            self.front.set(Some(at));
        }
        is_first
    }

    pub fn has_window(&self, id: u64) -> bool {
        self.windows.iter().any(|e| e.id == id)
    }

    /// The window that enters is on the way of the window `root`.
    pub fn goes_along(&mut self, id: u64, root: u64) {
        for e in self.windows.iter_mut().filter(|e| e.id == id) {
            e.along = Some(root);
        }
    }

    /// The window's own are those `from` one up to another of the pass's.
    pub fn has(&self, id: u64, from: usize, to: usize) {
        if from < to && self.windows.iter().any(|e| e.id == id) {
            self.spans.borrow_mut().push(Span { id, from, to });
        }
    }

    /// So many elements were put in front of them all.
    pub fn after(&self, n: usize) {
        for s in self.spans.borrow_mut().iter_mut() {
            (s.from, s.to) = (s.from + n, s.to + n);
        }
        self.front.set(self.front.get().map(|at| at + n));
    }

    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "stats": self.stats,
            "windows": self.windows.iter().map(|e| serde_json::json!({ "id": e.id, "strength": e.look.strength, "size": e.look.size, "halved": e.is_halved })).collect::<Vec<_>>(),
        })
    }
}

impl Comp {
    /// A window has just been given its place, with its first picture.
    pub fn window_enters(&mut self, w: &Window) {
        if !self.entering.is_on {
            return;
        }
        let id = win_id(w);
        self.entering.windows.retain(|e| e.id != id);
        match self.may_enter(w) {
            Ok((pixels, is_halved)) => {
                let (look, speed) = look(Duration::ZERO, self.reduced_motion);
                self.entering.windows.push(Enter { id, since: None, look, speed, middle: Default::default(), pixels, is_halved, along: None });
                self.entering.stats.entered += 1;
            }
            Err(why) => {
                tracing::debug!("a window comes at once: {why}");
                self.entering.stats.at_once += 1;
                self.entering.stats.why = Some(why.into());
            }
        }
    }

    /// The pixels it counts for, and whether its picture is at half its size; or why it comes at once.
    fn may_enter(&self, w: &Window) -> Result<(u64, bool), &'static str> {
        if self.lock.is_shut() {
            return Err("the screen is locked");
        }
        if matches!(crate::mode::mode_of(w), crate::mode::Mode::Fullscreen { .. }) {
            return Err("it is full screen");
        }
        // A window of a desktop that is not seen has no frame to begin in.
        if !self.windows_in_sight().any(|s| s == w) {
            return Err("its desktop is out of sight");
        }
        let screen = self.window_screen(w);
        if self.screens[screen].row.is_moving() {
            return Err("its screen's desktops move");
        }
        if self.mode_front_fullscreen(screen) && self.windows_in_sight().next_back() != Some(w) {
            return Err("it is under a full-screen window");
        }
        if self.entering.windows.len() >= WINDOWS_MAX {
            return Err("as many as may be are on their way");
        }
        let scale = self.draw_scale(screen);
        let of = |size: Size<i32, smithay::utils::Logical>| pixels(Rect::from_size(size.to_physical_precise_round(scale)));
        let own = of(self.frame_rect(w).map_or_else(|| crate::shape::geometry(w).size, |r| r.size));
        let out = of(self.output_rect(screen).size);
        let (moving, most) = if self.backend.is_pixman() {
            (self.entering.pixels() + self.leaving.windows_pixels(), MOVING_MAX.min(2 * out))
        } else {
            (self.entering.pixels(), 2 * out)
        };
        let is_halved = own > MOVING_MAX && self.backend.is_pixman() && !self.entering.has_halved() && !self.leaving.has_halved();
        let holds = if is_halved { own / 4 } else { own };
        if moving.saturating_add(holds) > most {
            return Err("those on their way are as large as may be");
        }
        Ok((holds, is_halved))
    }

    /// The desktops of `screen` move (row.rs): each of its windows on the way in is there, and none is
    /// leaving any more.
    pub fn windows_stand(&mut self, screen: ScreenId) {
        self.leaving.windows_end(screen);
        let mut windows = std::mem::take(&mut self.entering.windows);
        windows.retain(|e| self.windows().find(|w| win_id(w) == e.id).is_some_and(|w| self.window_screen(w) != screen));
        self.entering.windows = windows;
    }

    /// Before each frame of `screen`: each entering is as it is now, and those that are there let go.
    pub fn entering_prepare(&mut self, screen: ScreenId) {
        if self.entering.windows.is_empty() {
            return;
        }
        let (now, held, is_reduced) = (Instant::now(), self.entering.held, self.reduced_motion);
        // A first frame is one refresh along: what it shows is seen then.
        let first = now.checked_sub(self.frame_duration(screen)).unwrap_or(now);
        let (corner, scale) = (self.output_rect(screen).loc, 1.0);
        let mut windows = std::mem::take(&mut self.entering.windows);
        windows.retain_mut(|e| {
            let Some(w) = self.windows().find(|w| win_id(w) == e.id) else { return false };
            if matches!(crate::mode::mode_of(w), crate::mode::Mode::Fullscreen { .. }) {
                return false;
            }
            // Its desktop has gone out of sight: it is there when that one is seen again.
            if !self.windows_in_sight().any(|s| s == w) {
                return false;
            }
            // It is another screen's.
            if !self.windows_shown(screen).any(|s| s == w) {
                return true;
            }
            if let Some(root) = e.along {
                (e.look, e.speed) = (Look { strength: 1.0, size: 1.0 }, 0.0);
                return self.ways.has(root);
            }
            let Some(at) = self.space.element_location(w) else { return false };
            e.middle = self.middle_of(w, at, at + self.space.slide(w), corner, scale);
            let since = *e.since.get_or_insert(first);
            (e.look, e.speed) = look(held.unwrap_or_else(|| now.saturating_duration_since(since)), is_reduced);
            held.is_some() || e.look.strength <= 1.0 - ENDED
        });
        self.entering.windows = windows;
    }

    /// Whether `screen`'s next frame differs from this one for a window entering.
    pub fn enters_on(&self, screen: ScreenId) -> bool {
        self.windows_shown(screen).any(|w| self.entering.runs(win_id(w)))
    }

    /// The check's: every entrance held at `t`, or let run, those held from their start.
    pub fn hold_entering(&mut self, t: Option<Duration>) {
        self.entering.held = t;
        for e in &mut self.entering.windows {
            e.since = None;
        }
        self.schedule_redraw();
    }
}

/// All of what a window is made of, `parts`: none where that is more than two screens of `out` hold.
pub(crate) fn whole_within(parts: impl Iterator<Item = Rect>, out: Size<i32, Physical>) -> Option<Rect> {
    let most = 2 * pixels(Rect::from_size(out));
    // (A surface may be placed as far as its client likes.)
    let all = parts.filter(|r| !r.is_empty()).try_fold(None, |all: Option<Rect>, r| {
        let now = all.map_or(r, |a| merge(a, r));
        (pixels(now) <= most).then_some(Some(now))
    });
    all.flatten()
}

/// The pictures of the windows entering on a screen, by its last pass.
pub type Pictures<T> = Vec<Picture<T>>;

pub struct Picture<T> {
    window: u64,
    tex: T,
    /// On the way from the dock: each half as large as the one before, as far as one was needed.
    smaller: Vec<T>,
    /// Its size, the parts it was drawn of (each one's place in it), and what it showed of them.
    size: Size<i32, Physical>,
    parts: Vec<(Id, CommitCounter, Rect)>,
    states: RenderElementStates,
    /// As an element of the pass, and where and how strong it was drawn last.
    id: Id,
    commit: CommitCounter,
    last: (Rect, f64),
}

impl<T: Texture + Clone> Picture<T> {
    /// The smallest of its pictures that has as many pixels as are drawn of it. `half` makes the next one.
    fn for_size(&mut self, drawn: Size<i32, Physical>, mut half: impl FnMut(&T) -> Option<T>) -> T {
        for n in 0.. {
            let now = if n == 0 { &self.tex } else { &self.smaller[n - 1] };
            if !holds((now.width() / 2, now.height() / 2), drawn) {
                return now.clone();
            }
            if self.smaller.len() == n {
                let Some(next) = half(now) else { return now.clone() };
                self.smaller.push(next);
            }
        }
        self.tex.clone()
    }
}

/// Each window entering, made one element of the pass from those it has (`Entering::has`), its
/// materials with their blurs. What was shown of its surfaces is returned. One that cannot be drawn
/// so is left as it is at rest.
#[allow(clippy::too_many_arguments)]
fn gather<R>(
    r: &mut R,
    elems: &mut Vec<OutElem<R>>,
    s: &SceneInput<'_>,
    scale: f64,
    out: Size<i32, Physical>,
    kept: &mut Pictures<R::TextureId>,
    half: impl Fn(&mut R, &R::TextureId) -> Option<R::TextureId>,
    draw: impl Fn(&mut R, &[OutElem<R>], Rect, bool) -> Result<(R::TextureId, RenderElementStates), String>,
) -> Option<RenderElementStates>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let spans = s.entering.spans.borrow();
    if spans.is_empty() {
        kept.clear();
        return None;
    }
    let mut before = std::mem::take(kept);
    let mut states = RenderElementStates::default();
    let mut front = Vec::new();
    // Back to front, so that the places of those further in front stay as they are.
    for span in spans.iter().rev() {
        let Some(e) = s.entering.windows.iter().find(|e| e.id == span.id) else { continue };
        let middle = (e.middle.0 * scale, e.middle.1 * scale);
        let own = &elems[span.from..span.to];
        // (Of one from the dock, also what is past the screen's edge at its place.)
        let within = match e.along {
            Some(_) => whole_within(own.iter().map(|e| e.geometry(Scale::from(scale))), out).unwrap_or_else(|| Rect::from_size(out)),
            None => reach(out, middle),
        };
        // (Each on its own: a surface may be placed as far as its client likes.)
        let region = own.iter().filter_map(|e| e.geometry(Scale::from(scale)).intersection(within)).reduce(merge);
        let region = region.map(|r| if e.is_halved { even(r) } else { r });
        let Some(region) = region.filter(|r| !r.is_empty() && r.size.w <= s.max_side && r.size.h <= s.max_side) else { continue };
        let parts: Vec<_> = own
            .iter()
            .map(|e| {
                let geo = e.geometry(Scale::from(scale));
                let at = (geo.loc.x.saturating_sub(region.loc.x), geo.loc.y.saturating_sub(region.loc.y));
                (e.id().clone(), e.current_commit(), Rect::new(at.into(), geo.size))
            })
            .collect();
        let was = before.iter().position(|p| p.window == span.id).map(|i| before.swap_remove(i));
        let (is_same, mut p) = match was {
            Some(p) if p.size == region.size && p.parts == parts => (true, p),
            was => {
                let (tex, shown) = match draw(r, own, region, e.is_halved) {
                    Ok(drawn) => drawn,
                    Err(why) => {
                        tracing::warn!("a window comes at once: no picture of it: {why}");
                        continue;
                    }
                };
                let (id, commit) = was.map_or_else(|| (Id::new(), CommitCounter::default()), |p| (p.id, p.commit));
                (false, Picture { window: span.id, tex, smaller: Vec::new(), size: region.size, parts, states: shown, id, commit, last: Default::default() })
            }
        };
        let along = e.along.and_then(|root| s.ways.carried(root, region, scale));
        let now = along.unwrap_or_else(|| (placed(region, middle, e.look.size, 1.0, Point::default()), e.look.strength));
        if !is_same || now != p.last {
            p.commit.increment();
            p.last = now;
        }
        states.states.extend(p.states.states.iter().map(|(id, st)| (id.clone(), *st)));
        let tex = if along.is_some() { p.for_size(now.0.size, |t| half(r, t)) } else { p.tex.clone() };
        let element = OutElems::Leaving(LeavingElement::new(r.context_id(), tex, p.id.clone(), p.commit, now.1, now.0));
        match s.entering.front.get().filter(|_| along.is_some()) {
            // (After the loop, for the places of the others.)
            Some(_) => {
                elems.drain(span.from..span.to);
                front.push(element);
            }
            None => drop(elems.splice(span.from..span.to, [element])),
        }
        kept.push(p);
    }
    if let Some(at) = s.entering.front.get() {
        elems.splice(at..at, front.into_iter().rev());
    }
    Some(states)
}

/// `gather` with OpenGL ES, once the pass's materials have their blurs and its filter is set.
pub fn gather_gles(r: &mut GlesRenderer, elems: &mut Vec<OutElem<GlesRenderer>>, s: &SceneInput<'_>, scale: f64, out: Size<i32, Physical>, kept: &mut Pictures<GlesTexture>) -> Option<RenderElementStates> {
    let times = crate::card_times::of(r);
    gather(r, elems, s, scale, out, kept, half_gles, |r, own, region, _| {
        if let Some(t) = &times {
            t.begin_on(r, Step::Window);
        }
        let drawn = window_gles(r, own, region, scale);
        // (Closed whether or not that worked.)
        if let Some(t) = &times {
            t.end_on(r, Step::Window);
            t.pixels(Step::Window, pixels(Rect::from_size(region.size)), 0);
        }
        drawn
    })
}

fn window_gles(r: &mut GlesRenderer, own: &[OutElem<GlesRenderer>], region: Rect, scale: f64) -> Result<(GlesTexture, RenderElementStates), String> {
    let mut tex = Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Abgr8888, (region.size.w, region.size.h).into()).map_err(|e| e.to_string())?;
    let states = {
        let mut target = r.bind(&mut tex).map_err(|e| e.to_string())?;
        draw_onto(r, &mut target, own, region, scale, CLEAR)?
    };
    Ok((tex, states))
}

/// `gather` with pixman, a large picture at its size of the moment (leaving.rs, `prepass_pixman`).
pub fn gather_pixman(r: &mut PixmanRenderer, elems: &mut Vec<OutElem<PixmanRenderer>>, s: &SceneInput<'_>, scale: f64, out: Size<i32, Physical>, kept: &mut Pictures<PixmanTexture>) -> Option<RenderElementStates> {
    let states = gather(r, elems, s, scale, out, kept, half_pixman, |r, own, region, is_halved| {
        if is_halved {
            let mut all = RenderElementStates::default();
            let tex = halved(r, region, |r, image, band| {
                let mut target = r.bind(image).map_err(|e| format!("{e:?}"))?;
                for (id, st) in draw_onto::<PixmanRenderer>(r, &mut target, own, band, scale, CLEAR)?.states {
                    // (Shown is what a band of it is, though another band has none of it.)
                    let was = all.states.entry(id).or_insert(st);
                    if was.visible_area == 0 {
                        *was = st;
                    }
                }
                Ok(())
            })?;
            return Ok((tex, all));
        }
        let mut image = Offscreen::<pixman::Image<'static, 'static>>::create_buffer(r, PIXMAN_ORDER, (region.size.w, region.size.h).into()).map_err(|e| format!("{e:?}"))?;
        let states = {
            let mut target = r.bind(&mut image).map_err(|e| format!("{e:?}"))?;
            draw_onto::<PixmanRenderer>(r, &mut target, own, region, scale, CLEAR)?
        };
        Ok((PixmanTexture::from(image), states))
    })?;
    crate::leaving::prepass_pixman(r, elems);
    Some(states)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_whole_window_is_that_of_two_screens_at_most() {
        let r = |x: i32, y: i32, w: i32, h: i32| Rect::new((x, y).into(), (w, h).into());
        let out: Size<i32, Physical> = (1000, 800).into();
        let of = |parts: &[Rect]| whole_within(parts.iter().copied(), out);
        // Past the screen's edge, and with a part that is nowhere.
        assert_eq!(of(&[r(-300, 100, 600, 400), r(5000, 5000, 0, 0), r(-320, 80, 640, 440)]), Some(r(-320, 80, 640, 440)));
        assert_eq!(of(&[r(0, 0, 2000, 800)]), Some(r(0, 0, 2000, 800)));
        assert_eq!(of(&[r(0, 0, 2000, 801)]), None);
        assert_eq!(of(&[r(0, 0, 100, 100), r(40_000, 0, 100, 100)]), None);
        assert_eq!(of(&[]), None);
    }

    #[test]
    fn it_comes_from_nothing_to_itself() {
        let at = |ms, is_reduced| look(Duration::from_millis(ms), is_reduced);
        assert_eq!(at(0, false), (Look { strength: 0.0, size: SIZE }, 0.0));
        assert_eq!(at(0, true), (Look { strength: 0.0, size: 1.0 }, 0.0));
        // A refresh along, it is there to be seen; then more at each.
        let first = look(Duration::from_micros(16_667), false).0.strength;
        assert!((0.06..0.08).contains(&first), "{first}");
        for is_reduced in [false, true] {
            assert!((0..400).all(|ms| at(ms, is_reduced).0.strength <= at(ms + 1, is_reduced).0.strength));
            assert!(at(320, is_reduced).0.strength > 1.0 - ENDED);
        }
        // Its last step is less than a pixel of a wide screen.
        const { assert!((1.0 - SIZE) * ENDED * 5120.0 < 1.0) };
    }

    #[test]
    fn its_speed_is_what_it_gains() {
        for ms in [20, 40, 80, 160] {
            let (a, b) = (look(Duration::from_micros(ms * 1000 - 50), false).0, look(Duration::from_micros(ms * 1000 + 50), false).0);
            let speed = look(Duration::from_millis(ms), false).1;
            assert!(((b.strength - a.strength) / 1e-4 - speed).abs() < 0.01, "{ms}");
        }
    }
}
