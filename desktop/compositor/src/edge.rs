//! The end edge of the desktop's area, which the desktop's program may have moved in, to have a
//! surface of its own beside it (T1731; kit/docs/proposals/notifications-and-controls.md, 7).
//!
//! The windows, the wallpaper and the dock keep their places and sizes: the area they are seen in
//! (corners.rs) gets narrower, and no window is told, resized or drawn anew. What lies beside it is
//! black, with that surface over it.
//!
//! - **Which surface**: the one whose namespace the piece's file gives (`area = NAMESPACE`,
//!   pieces.rs), made by that piece's process that runs now. The newest is the one, if there are
//!   two; the other is told `closed`. It is on the main screen, whatever output it names.
//! - **Its place** is at the screen's end, under the bar down to the bottom, whatever edges it asks
//!   for: as wide as it asks to be, half the screen at most. It has that place always, and it is
//!   drawn there at its full size from the first frame: the edge that moves uncovers it. So it is
//!   told its size, its scale and its frames also while the edge is away, and is ready at once.
//! - **In** goes with `{"area":"in","end":392}` on the piece's feed (feed.rs), the points from the
//!   screen's end. The surface has a buffer, asks for the keyboard exclusively and is on the top or
//!   the overlay layer; while it is not so yet, the ask waits. An open menu closes first.
//! - **Back** goes with `{"area":"back"}`, and by itself (`Why`). It never waits for the program: one
//!   that hangs does not hold the edge.
//! - **The movement** is the standard Move (kit/docs/motion.md): a spring with no bounce, 0.4 s in and
//!   0.3 s back, with a step a refresh. Turned round in the middle it goes on from the place and the
//!   speed it has. With reduced motion, and where `Why` says so, the edge is there at once.
//! - **Input**: beside the area a press reaches the surface, or nothing. One on the area, or on
//!   another screen, gives the edge back and does nothing else, as with a menu. The bar, its menus and
//!   the overlay layer are reached as ever. The keyboard is the surface's while the edge is in, and
//!   goes back to the window that had it.
//! - **What is drawn again** as it moves is what lies between the old edge and the new one, and the
//!   corners. What is drawn beside it is in the scene all the time, at one place, and says of itself
//!   which part is seen (`Beside`, `Black`): an element that came, went or claimed to hide what is
//!   behind it would have the library draw everything under it again.
//!
//! `end` is the right side today, whatever the language. A language that is written from the right will
//! want the left one; nothing is built for it.

use std::{collections::VecDeque, num::NonZeroU32, time::Duration};

use smithay::{
    backend::renderer::{
        Color32F, Frame, Renderer,
        element::{Element, Id, Kind, RenderElement},
        utils::{CommitCounter, DamageSet},
    },
    desktop::{LayerSurface, PopupManager, WindowSurfaceType, layer_map_for_output},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Buffer, IsAlive, Logical, Physical, Point, Rectangle, Scale, Size, Transform, user_data::UserDataMap},
    wayland::{
        compositor::{get_parent, with_states},
        shell::wlr_layer::{Anchor, ExclusiveZone, Layer, LayerSurface as WlrLayerSurface, LayerSurfaceCachedState, Margins},
    },
};

use crate::{corners::reserves_top, launcher::takes_the_keyboard, screens::ScreenId, state::Comp};

/// How long the movement takes, as the standard set counts it: at rest after half as long again.
const IN: f64 = 0.4;
const BACK: f64 = 0.3;
/// Nearer than this to its place, in points, and that slow, the edge is there.
const NEAR: f64 = 0.25;
/// How many places of the edge the black remembers, to say what changed since: a buffer's age and
/// a pass or two that drew nothing.
const WERE: usize = 8;

/// What the piece says on its feed, one line each: `{"area":"in","end":392}`, `{"area":"back"}`.
#[derive(Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(try_from = "Line")]
pub enum Say {
    In(NonZeroU32),
    Back,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    area: Word,
    end: Option<NonZeroU32>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Word {
    In,
    Back,
}

impl TryFrom<Line> for Say {
    type Error = &'static str;

    fn try_from(l: Line) -> Result<Self, Self::Error> {
        match (l.area, l.end) {
            (Word::In, Some(end)) => Ok(Say::In(end)),
            (Word::Back, None) => Ok(Say::Back),
            _ => Err("not a word on the desktop's area"),
        }
    }
}

/// Why the edge went back, or an ask for it came to nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The piece said so.
    Asked,
    /// A press on the area, or on another screen.
    Press,
    /// Another surface has the keyboard: the launcher, a system prompt.
    Keyboard,
    /// The screen is locked.
    Lock,
    /// A window is over the whole screen.
    FullScreen,
    /// The surface went or cannot be shown, or its piece is not heard any more.
    Surface,
    /// The main screen went.
    Screen,
}

impl Why {
    /// As the feed says it.
    fn word(self) -> &'static str {
        match self {
            Why::Asked => "asked",
            Why::Press => "press",
            Why::Keyboard => "keyboard",
            Why::Lock => "lock",
            Why::FullScreen => "fullScreen",
            Why::Surface => "surface",
            Why::Screen => "screen",
        }
    }

    /// There is nothing left to move over.
    fn is_at_once(self) -> bool {
        matches!(self, Why::Lock | Why::FullScreen | Why::Screen)
    }
}

/// The edge on its way: a spring that only just does not swing.
#[derive(Clone, Copy, Debug)]
struct Way {
    /// How far from its place it is, in points, and how fast it goes, in points a second.
    left: f64,
    speed: f64,
    /// 2π over the movement's time.
    rate: f64,
    /// The refresh these are of, in microseconds. None: it has not begun.
    since: Option<u64>,
}

impl Way {
    /// The same way, `t` later.
    fn after(self, t: Duration) -> Way {
        let t = t.as_secs_f64();
        let push = self.speed + self.rate * self.left;
        let fades = (-self.rate * t).exp();
        Way { left: (self.left + push * t) * fades, speed: (self.speed - self.rate * push * t) * fades, ..self }
    }

    fn is_over(&self) -> bool {
        self.left.abs().max(self.speed.abs() / self.rate) < NEAR
    }
}

pub struct Edge {
    /// What lies beside the area, while the piece has it.
    surface: Option<LayerSurface>,
    /// The width its last commit asked for.
    asked: i32,
    /// How far in the edge is to be, in points, once the surface can be shown.
    wanted: Option<NonZeroU32>,
    /// How far in it is, or goes; 0: away.
    end: i32,
    /// The asks that are over, and why the last one is.
    backs: u64,
    why: Option<Why>,
    /// Where the edge is now, in points from the screen's end, and its way on.
    at: f64,
    way: Option<Way>,
    /// The black's name in the scene; how often the edge moved, and where it was before each of
    /// the last times, the latest first.
    id: Id,
    commit: CommitCounter,
    were: VecDeque<f64>,
}

impl Default for Edge {
    fn default() -> Self {
        Self {
            surface: None,
            asked: 0,
            wanted: None,
            end: 0,
            backs: 0,
            why: None,
            at: 0.0,
            way: None,
            id: Id::new(),
            commit: CommitCounter::default(),
            were: VecDeque::new(),
        }
    }
}

impl Edge {
    /// Whether a surface is the one that lies beside the area.
    pub fn is_it(&self, surface: &WlSurface) -> bool {
        self.surface.as_ref().is_some_and(|l| l.wl_surface() == surface)
    }

    /// The surface, while the edge is in or on its way there: seen, with the keyboard and its menus.
    pub fn shown(&self) -> Option<&LayerSurface> {
        self.surface.as_ref().filter(|_| self.end > 0)
    }

    /// Whether a layer surface is the one beside the area, while the edge is away.
    pub fn is_kept(&self, surface: &WlrLayerSurface) -> bool {
        self.end == 0 && self.surface.as_ref().is_some_and(|l| l.layer_surface() == surface)
    }

    /// Whether anything of it is in the scene.
    pub fn is_drawn(&self) -> bool {
        self.surface.is_some() || self.at > 0.0
    }

    /// Where the edge is, in points from the screen's end.
    pub fn at(&self) -> f64 {
        self.at
    }

    pub fn moves(&self) -> bool {
        self.way.is_some()
    }

    /// How the piece's state line says it.
    pub fn told(&self) -> serde_json::Value {
        match self.why.filter(|_| self.end == 0) {
            Some(why) => serde_json::json!({"end": 0, "backs": self.backs, "why": why.word()}),
            None => serde_json::json!({"end": self.end, "backs": self.backs}),
        }
    }

    /// How many pixels of a pass `w` pixels wide lie beside the area.
    pub fn px(&self, scale: f64, w: i32) -> i32 {
        px(self.at, scale, w)
    }

    /// The black of a pass, whose pixels under the bar are `all`.
    pub fn black(&self, all: Rectangle<i32, Physical>, scale: f64) -> Black {
        let from = |at: f64| all.size.w - px(at, scale, all.size.w);
        Black { id: self.id.clone(), commit: self.commit, all, from: from(self.at), were: self.were.iter().map(|at| from(*at)).collect() }
    }

    fn stands(&mut self, at: f64) {
        if at != self.at {
            self.were.push_front(self.at);
            self.were.truncate(WERE);
            self.at = at;
            self.commit.increment();
        }
    }
}

fn px(at: f64, scale: f64, w: i32) -> i32 {
    ((at * scale).round() as i32).clamp(0, w.max(0))
}

/// `rects` cut to `part`, all from one corner.
fn cut(rects: &[Rectangle<i32, Physical>], part: Rectangle<i32, Physical>) -> Vec<Rectangle<i32, Physical>> {
    rects.iter().filter_map(|r| r.intersection(part)).filter(|r| !r.is_empty()).collect()
}

/// An element that lies beside the area: at its place all the time, drawn as far as the edge has
/// uncovered it. It says of no part that it hides what is behind it, and is given to no plane.
pub struct Beside<E> {
    inner: E,
    /// Its part that is seen, from its own corner.
    part: Rectangle<i32, Physical>,
}

impl<E: Element> Beside<E> {
    /// `strip`: what lies beside the edge, in the pass's pixels.
    pub fn new(inner: E, strip: Rectangle<i32, Physical>, scale: f64) -> Self {
        let geo = inner.geometry(Scale::from(scale));
        let own = Rectangle::new(strip.loc - geo.loc, strip.size);
        let part = own.intersection(Rectangle::from_size(geo.size)).unwrap_or_default();
        Beside { inner, part }
    }

    /// Of the pass's pixels `whole`, where it is, those it draws.
    pub fn seen(&self, whole: Rectangle<i32, Physical>) -> Rectangle<i32, Physical> {
        Rectangle::new(whole.loc + self.part.loc, self.part.size)
    }
}

impl<E: Element> Element for Beside<E> {
    fn id(&self) -> &Id {
        self.inner.id()
    }

    fn current_commit(&self) -> CommitCounter {
        self.inner.current_commit()
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        self.inner.src()
    }

    fn transform(&self) -> Transform {
        self.inner.transform()
    }

    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.inner.geometry(scale)
    }

    fn location(&self, scale: Scale<f64>) -> Point<i32, Physical> {
        self.inner.location(scale)
    }

    /// (What the edge uncovered since is the black's to say.)
    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        DamageSet::from_slice(&cut(&self.inner.damage_since(scale, commit), self.part))
    }

    fn alpha(&self) -> f32 {
        self.inner.alpha()
    }

    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl<R: Renderer, E: RenderElement<R>> RenderElement<R> for Beside<E> {
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, Buffer>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&UserDataMap>,
    ) -> Result<(), R::Error> {
        let seen = cut(damage, self.part);
        if seen.is_empty() {
            return Ok(());
        }
        self.inner.draw(frame, src, dst, &seen, opaque_regions, cache)
    }
}

/// The black beside the area, from the edge to the screen's end.
pub struct Black {
    id: Id,
    commit: CommitCounter,
    all: Rectangle<i32, Physical>,
    /// Where the edge is, from the corner of `all`; and where it was before each of the last
    /// times it moved, the latest first.
    from: i32,
    were: Vec<i32>,
}

impl Black {
    fn part(&self) -> Rectangle<i32, Physical> {
        Rectangle::new((self.from, 0).into(), (self.all.size.w - self.from, self.all.size.h).into())
    }

    /// The pass's pixels it draws.
    pub fn seen(&self) -> Rectangle<i32, Physical> {
        let part = self.part();
        Rectangle::new(self.all.loc + part.loc, part.size)
    }
}

impl Element for Black {
    fn id(&self) -> &Id {
        &self.id
    }

    fn current_commit(&self) -> CommitCounter {
        self.commit
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        Rectangle::from_size((1.0, 1.0).into())
    }

    fn geometry(&self, _scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.all
    }

    /// What lies between the edge as it was at that commit and as it is.
    fn damage_since(&self, _scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        let was = match self.commit.distance(commit) {
            Some(0) => return DamageSet::default(),
            Some(n) => self.were.get(n - 1).copied(),
            None => None,
        };
        let (a, b) = was.map_or((0, self.all.size.w), |was| (was.min(self.from), was.max(self.from)));
        DamageSet::from_slice(&[Rectangle::new((a, 0).into(), (b - a, self.all.size.h).into())])
    }
}

impl<R: Renderer> RenderElement<R> for Black {
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        _src: Rectangle<f64, Buffer>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        _opaque_regions: &[Rectangle<i32, Physical>],
        _cache: Option<&UserDataMap>,
    ) -> Result<(), R::Error> {
        let seen = cut(damage, self.part());
        if seen.is_empty() {
            return Ok(());
        }
        frame.draw_solid(dst, &seen, Color32F::BLACK)
    }
}

/// The width a surface has that asks for `asked` points, on a screen `all` points wide.
fn width(asked: i32, all: i32) -> i32 {
    let half = all / 2;
    if asked > 0 { asked.min(half) } else { half }
}

/// The surface at the screen's end, under the bar down to the bottom. Each commit brings back what
/// it asked for.
fn lay(surface: &WlSurface, width: i32, top: i32) {
    with_states(surface, |states| {
        let mut state = states.cached_state.get::<LayerSurfaceCachedState>();
        let state = state.current();
        state.anchor = Anchor::TOP | Anchor::RIGHT | Anchor::BOTTOM;
        state.margin = Margins { top, ..Margins::default() };
        state.exclusive_zone = ExclusiveZone::DontCare;
        state.size = (width, 0).into();
    });
}

impl Comp {
    // -----------------------------------------------------------------------
    // Its surface

    /// A layer surface was made: whether it is the one that lies beside the area, which is then
    /// put there.
    pub fn edge_made(&mut self, layer: &LayerSurface) -> bool {
        let Some(i) = self.shell.iter().position(|p| p.area.is_some()) else { return false };
        match crate::launcher::is_of(self, layer, i, self.shell[i].area.as_deref()) {
            None => return false,
            Some(false) => return true,
            Some(true) => {}
        }
        if let Some(before) = self.edge_let_go() {
            before.layer_surface().send_close();
        }
        (self.edge.surface, self.edge.asked) = (Some(layer.clone()), 0);
        let main = self.main_screen();
        if let Err(e) = layer_map_for_output(&self.screens[main].output).map_layer(layer) {
            tracing::warn!("the surface beside the desktop's area: {e}");
        }
        true
    }

    /// Its surface is it no more, and is shown nowhere.
    fn edge_let_go(&mut self) -> Option<LayerSurface> {
        let l = self.edge.surface.take()?;
        layer_map_for_output(&self.screens[self.main_screen()].output).unmap_layer(&l);
        self.edge_menus_end(&l);
        self.edge_back(Why::Surface);
        Some(l)
    }

    /// A layer surface goes, or the surface under one.
    pub fn edge_gone(&mut self, surface: &WlSurface) {
        if self.edge.is_it(surface) {
            self.edge_let_go();
        }
    }

    /// Shell process `i` ended: its surface goes with it, whatever still holds its connection.
    pub fn edge_died(&mut self, i: usize) {
        if self.shell[i].area.is_some() {
            self.edge_let_go();
        }
    }

    /// Its surface committed: it is laid where it belongs, whatever it asks for.
    pub fn edge_commit(&mut self, surface: &WlSurface) {
        if let Some(l) = self.edge.surface.as_ref().filter(|l| l.wl_surface() == surface) {
            self.edge.asked = l.cached_state().size.w;
            let (width, top) = self.edge_place();
            lay(surface, width, top);
        }
    }

    /// Its width and how far from the screen's top it starts, on the screen as it is now.
    fn edge_place(&self) -> (i32, i32) {
        let main = self.main_screen();
        (width(self.edge.asked, self.output_rect(main).size.w), self.corners_top(main))
    }

    /// Whether the surface can be shown, with the keyboard.
    fn edge_is_ready(&self) -> bool {
        self.edge.surface.as_ref().is_some_and(takes_the_keyboard)
    }

    /// Its menus go: nobody would see them.
    fn edge_menus_end(&mut self, l: &LayerSurface) {
        self.end_menus_of(l.wl_surface());
        // (The ones with no grab: nothing else ends them.)
        let popups: Vec<_> = PopupManager::popups_for_surface(l.wl_surface()).map(|(p, _)| p).collect();
        for p in &popups {
            let _ = PopupManager::dismiss_popup(l.wl_surface(), p);
        }
    }

    // -----------------------------------------------------------------------
    // In and back

    /// What the piece said on its feed.
    pub fn edge_said(&mut self, say: Say) {
        match say {
            Say::In(end) => {
                self.edge.wanted = Some(end);
                self.layers_changed();
            }
            Say::Back => self.edge_back(Why::Asked),
        }
    }

    /// The edge goes back, and an ask that waits is over. Nothing where there is neither.
    pub fn edge_back(&mut self, why: Why) {
        if self.edge_over(why) {
            self.layers_changed();
        }
    }

    /// The layer surfaces, the lock or the screen are another: whether the edge may stay in, or go
    /// in now. From `layers_changed`, before the keyboard goes where it belongs.
    pub fn edge_look(&mut self) {
        let main = self.main_screen();
        // Its place, where the bar or the screen is another.
        if let Some(l) = self.edge.surface.clone().filter(IsAlive::alive) {
            let (width, top) = self.edge_place();
            let state = l.cached_state();
            if (state.size.w, state.margin.top) != (width, top) {
                lay(l.wl_surface(), width, top);
                layer_map_for_output(&self.screens[main].output).arrange();
            }
        }
        if self.edge.end == 0 && self.edge.wanted.is_none() {
            return;
        }
        let is_ready = self.edge_is_ready();
        let why = if self.lock.is_shut() {
            Why::Lock
        } else if self.screens[main].is_dark {
            Why::Screen
        } else if self.mode_front_fullscreen(main) {
            Why::FullScreen
        } else if self.exclusive_over_edge().is_some() {
            Why::Keyboard
        } else if self.edge.end > 0 && !is_ready {
            Why::Surface
        } else {
            if is_ready && let Some(end) = self.edge.wanted.take() {
                self.edge_in(end);
            }
            return;
        };
        self.edge_over(why);
    }

    fn edge_in(&mut self, end: NonZeroU32) {
        let half = self.output_rect(self.main_screen()).size.w / 2;
        let end = i32::try_from(end.get()).unwrap_or(half).min(half);
        if end == self.edge.end {
            return;
        }
        if self.edge.end == 0
            && let Some((serial, menu)) = self.client_grab.as_ref().and_then(|g| Some((g.serial, g.popup.clone()?)))
        {
            self.end_menus(serial, menu);
        }
        (self.edge.end, self.edge.why) = (end, None);
        self.edge_moves(false);
        self.feed_area();
    }

    /// Whether there was anything to give back.
    fn edge_over(&mut self, why: Why) -> bool {
        let e = &mut self.edge;
        let was_in = e.end > 0;
        if e.wanted.take().is_none() && !was_in {
            return false;
        }
        (e.end, e.why) = (0, Some(why));
        e.backs += 1;
        tracing::debug!("the desktop's end edge is given back: {}", why.word());
        if was_in {
            self.edge_moves(why.is_at_once());
            if let Some(l) = self.edge.surface.clone() {
                self.edge_menus_end(&l);
            }
        }
        self.feed_area();
        true
    }

    /// The edge sets off for its place, or is there at once.
    fn edge_moves(&mut self, at_once: bool) {
        let e = &mut self.edge;
        let to = f64::from(e.end);
        if at_once || self.reduced_motion {
            e.way = None;
            e.stands(to);
        } else {
            let time = if e.end > 0 { IN } else { BACK };
            let (speed, since) = e.way.map_or((0.0, None), |w| (w.speed, w.since));
            e.way = Some(Way { left: e.at - to, speed, rate: std::f64::consts::TAU / time, since });
        }
        self.pointer_recheck = true;
        self.schedule_redraw_on(self.main_screen().bit());
    }

    /// A frame of `screen` begins: the edge's next step. From rest, it has moved for one refresh by
    /// its first frame.
    pub fn edge_frame(&mut self, screen: ScreenId) {
        if screen != self.main_screen() {
            return;
        }
        // (No layer surface changes as a window goes over the whole screen.)
        if (self.edge.end > 0 || self.edge.wanted.is_some()) && self.mode_front_fullscreen(screen) {
            self.edge_back(Why::FullScreen);
        }
        let Some(way) = self.edge.way else { return };
        let now = self.refresh_us(screen);
        let since = way.since.unwrap_or_else(|| now.saturating_sub(self.frame_duration(screen).as_micros() as u64));
        let way = way.after(Duration::from_micros(now.saturating_sub(since)));
        let to = f64::from(self.edge.end);
        if way.is_over() {
            self.edge.way = None;
            self.edge.stands(to);
        } else {
            self.edge.way = Some(Way { since: Some(now.max(since)), ..way });
            self.edge.stands(to + way.left);
        }
        // What is under a pointer that stands still may be another now.
        self.pointer_recheck = true;
    }

    // -----------------------------------------------------------------------
    // Input

    /// What lies beside the area now, in points of the plane.
    pub fn edge_strip(&self) -> Option<Rectangle<f64, Logical>> {
        let at = self.edge.at;
        if at <= 0.0 {
            return None;
        }
        let main = self.main_screen();
        let (out, top) = (self.output_rect(main).to_f64(), f64::from(self.corners_top(main)));
        Some(Rectangle::new((out.loc.x + out.size.w - at, out.loc.y + top).into(), Size::from((at, (out.size.h - top).max(0.0)))))
    }

    /// What is at `pos` of what the edge brought, `strip` beside it: a menu of the surface's, which
    /// may lie over the area too, the surface, or nothing. None: `pos` is elsewhere.
    pub fn edge_under(&self, strip: Rectangle<f64, Logical>, pos: Point<f64, Logical>) -> Option<Option<(WlSurface, Point<f64, Logical>)>> {
        let main = self.main_screen();
        let place = self.edge.shown().and_then(|l| Some((l, layer_map_for_output(&self.screens[main].output).layer_geometry(l)?.loc + self.output_rect(main).loc)));
        let find = |what| place.and_then(|(l, at)| l.surface_under(pos - at.to_f64(), what).map(|(s, p)| (s, (p + at).to_f64())));
        match find(WindowSurfaceType::POPUP | WindowSurfaceType::SUBSURFACE) {
            Some(menu) => Some(Some(menu)),
            None => strip.contains(pos).then(|| find(WindowSurfaceType::TOPLEVEL | WindowSurfaceType::SUBSURFACE)),
        }
    }

    /// A press at `pos`, before all else it does: whether it is over with this, and no client's.
    pub fn edge_press(&mut self, pos: Point<f64, Logical>) -> bool {
        // An ask that waits is taken back, and the press is what it is.
        if self.edge.end == 0 && self.edge.wanted.is_some() {
            self.edge_back(Why::Press);
            return false;
        }
        let under = self.surface_under(pos).map(|(s, _)| s);
        if self.edge_strip().is_some_and(|s| s.contains(pos)) {
            if under.is_some() {
                return false;
            }
            self.menu_press_outside(pos);
            return true;
        }
        if self.edge.end == 0 || under.is_some_and(|s| self.is_over_the_area(&s)) {
            return false;
        }
        self.menu_press_outside(pos);
        self.edge_back(Why::Press);
        true
    }

    /// Whether a surface is of the shell's that lie over the area, not in it: the bar, the overlay
    /// layer, what the edge brought, and their menus.
    fn is_over_the_area(&self, surface: &WlSurface) -> bool {
        let root = self.shell_root(surface);
        layer_map_for_output(&self.screens[self.surface_screen(&root)].output)
            .layer_for_surface(&root, WindowSurfaceType::TOPLEVEL)
            .is_some_and(|l| l.layer() == Layer::Overlay || self.edge.is_it(&root) || reserves_top(&l.cached_state()))
    }

    /// Whether the keyboard, on `focus`, may stay there while the edge is in: on the surface or a menu
    /// of its, or on one of the bar's, after which it comes back.
    pub fn edge_leaves(&self, focus: &WlSurface) -> bool {
        self.edge.end > 0 && (self.edge.is_it(focus) || self.in_popup(focus) && self.is_over_the_area(focus))
    }

    /// The surface that `surface` belongs to: over its subsurfaces and its menus.
    fn shell_root(&self, surface: &WlSurface) -> WlSurface {
        let up = |s: &WlSurface| {
            let mut root = s.clone();
            while let Some(parent) = get_parent(&root) {
                root = parent;
            }
            root
        };
        let root = up(surface);
        self.popups.find_popup(&root).and_then(|p| smithay::desktop::find_popup_root_surface(&p).ok()).map_or(root, |r| up(&r))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REFRESH: Duration = Duration::from_micros(16_667);

    fn way(from: f64, to: f64, time: f64) -> Way {
        Way { left: from - to, speed: 0.0, rate: std::f64::consts::TAU / time, since: None }
    }

    #[test]
    fn the_edge_goes_evenly_and_ends_in_time() {
        for (from, to, time) in [(0.0, 392.0, IN), (392.0, 0.0, BACK), (0.0, 1.0, IN)] {
            let (mut w, mut at, mut steps) = (way(from, to, time), from, 0);
            while !w.is_over() {
                w = w.after(REFRESH);
                let now = to + w.left;
                // On, and never past its place.
                assert!((now - at) * (to - from) > 0.0 && (to - now) * (to - from) >= 0.0, "{at} {now}");
                (at, steps) = (now, steps + 1);
            }
            assert!(f64::from(steps) * REFRESH.as_secs_f64() < 1.7 * time, "{steps} steps");
        }
        // Nine tenths of the way at 0.62 of its time (kit/docs/motion.md).
        let left = way(0.0, 100.0, IN).after(Duration::from_secs_f64(0.62 * IN)).left;
        assert!((-11.0..-9.0).contains(&left), "{left}");
    }

    #[test]
    fn the_steps_may_be_of_any_length() {
        let whole = way(0.0, 392.0, IN).after(REFRESH * 9);
        let steps = (0..9).fold(way(0.0, 392.0, IN), |w, _| w.after(REFRESH));
        assert!((whole.left - steps.left).abs() < 1e-6 && (whole.speed - steps.speed).abs() < 1e-6);
    }

    #[test]
    fn turned_round_it_keeps_its_place_and_its_speed() {
        let going = way(0.0, 392.0, IN).after(REFRESH * 6);
        let at = 392.0 + going.left;
        let back = Way { left: at, rate: std::f64::consts::TAU / BACK, ..going };
        // No jump: the next step is as long as the last, but for what the spring took.
        let before = 392.0 + way(0.0, 392.0, IN).after(REFRESH * 5).left;
        let next = back.after(REFRESH).left;
        assert!(next > at && next - at < at - before, "{before} {at} {next}");
        // And it ends where it goes, from one side.
        let mut w = back;
        while !w.is_over() {
            w = w.after(REFRESH);
            assert!(w.left > -NEAR);
        }
    }

    fn moved(ats: &[f64]) -> Black {
        let mut e = Edge::default();
        for at in ats {
            e.stands(*at);
        }
        e.black(Rectangle::new((0, 33).into(), (1280, 767).into()), 1.0)
    }

    #[test]
    fn what_changed_is_what_the_edge_went_over() {
        let b = moved(&[100.0, 150.0, 150.0, 120.0]);
        let since = |n: usize| b.damage_since(Scale::from(1.0), Some(CommitCounter::from(n))).to_vec();
        let strip = |x: i32, w: i32| vec![Rectangle::<i32, Physical>::new((x, 0).into(), (w, 767).into())];
        // It stood three times: at 100, at 150 and at 120 points from the end.
        assert_eq!(b.current_commit(), CommitCounter::from(3));
        assert!(since(3).is_empty());
        assert_eq!(since(2), strip(1130, 30));
        assert_eq!(since(1), strip(1160, 20));
        assert_eq!(since(0), strip(1160, 120));
        // One it does not remember: all of it.
        assert_eq!(b.damage_since(Scale::from(1.0), None).to_vec(), strip(0, 1280));
        let far = moved(&(1..=20).map(f64::from).collect::<Vec<_>>());
        assert_eq!(far.damage_since(Scale::from(1.0), Some(CommitCounter::from(11))).to_vec(), strip(0, 1280));
        assert_eq!(far.damage_since(Scale::from(1.0), Some(CommitCounter::from(12))).to_vec(), strip(1260, 8));
        assert_eq!(b.seen(), Rectangle::new((1160, 33).into(), (120, 767).into()));
    }

    #[test]
    fn a_surface_is_as_wide_as_it_asks_within_half_the_screen() {
        assert_eq!(width(392, 1280), 392);
        assert_eq!(width(900, 1280), 640);
        assert_eq!(width(0, 1280), 640);
    }

    #[test]
    fn the_words_of_the_piece() {
        let said = |line: &str| serde_json::from_str::<Say>(line).ok();
        assert_eq!(said(r#"{"area":"in","end":392}"#), NonZeroU32::new(392).map(Say::In));
        assert_eq!(said(r#"{"area":"back"}"#), Some(Say::Back));
        for bad in [r#"{"area":"in"}"#, r#"{"area":"in","end":0}"#, r#"{"area":"in","end":-3}"#, r#"{"area":"in","end":3.5}"#, r#"{"area":"back","end":3}"#, r#"{"area":"in","end":3,"start":3}"#, r#"{"area":true}"#] {
            assert_eq!(said(bad), None, "{bad}");
        }
    }
}
