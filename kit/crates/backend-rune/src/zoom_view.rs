//! A scroll area that zooms and pans what is in it (`zoomable`; T1118), drawn from the interface
//! thread: a pinch, a pan and the way of a command run with no work for the app, which is told
//! once, when all of it is at rest.
//!
//! Three elements: the scrolling one, a box in it as large as the content is zoomed, and the
//! content, laid out once at its own size and drawn by a live scale and place. The box gives the
//! scrolling its room, so that the edges, the glide and the bars are those of any scroll area. It is
//! laid out at the end of a pinch, and at the start of a command for where that goes; until then,
//! and while the content is on its way, only the drawing differs.
//!
//! The content is drawn at `place + fix - offset`: `offset` is what is scrolled, `place` runs on
//! the spring, and `fix` takes up each movement of the offset that the person did not make (a new
//! layout, a scroll asked for here), so that when each lands changes nothing that is drawn. What
//! the person scrolls is left in, and moves it at once, also while a command is on its way. Which
//! is which is [`Scrolled`]'s to say.
//!
//! The bars are those of any scroll area too, but told what is drawn, frame by frame, and not the box
//! ([`Bars`]): their thumbs grow and shrink with the content.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Condvar, LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use kit_core::NodeId;
use kit_core::protocol::Event;
use kit_core::tree::Node;
use kit_core::zoom_view::{By, Scrolled, Telling, View, Zoom, Zoomable};
use rune::present::{ScrollChromeDriver, VerticalNativeBarSnapshot};
use rune::{El, GesturePhase, Live, MagnifyEvent, OverscrollBehavior, ScrollPos, ScrollSource, Spring, Tx, WindowEvent, col, el};
use rune_el::runtime::scroll_watch::SCROLL_WATCH_STATE;
use serde_json::{Value, json};

use crate::live::shared;
use crate::view::Host;

/// How long nothing has moved when the view is at rest, and how long a command's way takes:
/// the spring's own rest, 1.5 times its duration (kit/docs/motion.md).
const REST: Duration = Duration::from_millis(150);
const WAY: Duration = Duration::from_millis(480);
/// How far content has to go past the view for a bar to be drawn (the renderer's).
const LEAST: f32 = 0.5;

struct Element {
    declared: Zoomable,
    key: String,
    view: View,
    scale: Live<f32>,
    place: Live<[f32; 2]>,
    fix: Live<[f32; 2]>,
    scrolled: Scrolled,
    /// The scrolling element, as last told.
    pos: Option<ScrollPos>,
    /// The offset last asked for, so that one the renderer gives otherwise is not asked for again.
    asked: Option<[f32; 2]>,
    /// The content as last drawn, in window points.
    drawn: Live<[f32; 4]>,
    /// Two fingers pan it, or rest on it since they did.
    is_held: bool,
    /// How often it was out of its bounds at rest, which nothing should leave it: for the recorder.
    mended: u32,
    /// How many commands of the app's were carried out.
    commands: u64,
    telling: Telling,
    /// The size its box was last built with ([`View::laid`]).
    built: [Option<f32>; 2],
    /// Until when it may still be on its way.
    moves_until: Option<Instant>,
    thumbs: Thumbs,
}

/// How the content gets from where it is drawn to where the view is.
#[derive(Clone, Copy, PartialEq)]
enum Goes {
    /// At once, under the fingers.
    At,
    /// On the spring, at the speed it has.
    Sprung,
    /// On the spring, from where the fingers left it.
    LetGo,
}

/// What the bars were last told, and until when each stays for content that has come to fit (the
/// runtime's clock; 0 for one that does not).
#[derive(Default)]
struct Thumbs {
    told: Option<ScrollPos>,
    stay_until: [f64; 2],
}

impl Element {
    fn new(key: &str, declared: Zoomable) -> Element {
        Element {
            declared,
            key: key.to_string(),
            view: View::new(declared),
            scale: Live::new(1.0),
            place: Live::new([0.0; 2]),
            fix: Live::new([0.0; 2]),
            scrolled: Scrolled::default(),
            pos: None,
            asked: None,
            drawn: Live::new([0.0; 4]),
            is_held: false,
            mended: 0,
            commands: 0,
            telling: Telling::default(),
            built: [None; 2],
            moves_until: None,
            thumbs: Thumbs::default(),
        }
    }

    /// Draws the view where it is: at once, or on the spring from where it is drawn.
    ///
    /// It leaves `fix` as it is. Only the last of what is told to a binding before a frame is heard,
    /// so a pinch that ends before its moves are drawn would spring from a place made for the old
    /// `fix`, far out of the view (T643).
    fn show(&mut self, goes: Goes) {
        self.moves_until = (goes != Goes::At).then(|| Instant::now() + 2 * WAY);
        let (at, fix, offset) = (self.view.at(), self.fix.get(), self.scrolled.offset());
        let (scale, place) = (self.view.scale(), [0, 1].map(|i| at[i] - fix[i] + offset[i]));
        match goes {
            Goes::At => {
                self.scale.snap(scale);
                self.place.snap(place);
            }
            Goes::Sprung => {
                self.scale.set(scale);
                self.place.set(place);
            }
            // Both, also the one that stays: `set` of what was just snapped says nothing, and then
            // the scale lands at once while the place springs from far off, with the content
            // already small: out of the view (T643).
            Goes::LetGo => {
                self.scale.set_with_velocity(scale, 0.0);
                self.place.set_with_velocity(place, [0.0; 2]);
            }
        }
    }

    /// The scale and the place it was drawn at in the last frame, from the view's corner: where it
    /// is, when nothing moves it.
    fn drawn(&self, port: [f32; 4]) -> (f32, [f32; 2]) {
        let (scale, at, size) = (self.view.scale(), self.view.at(), self.view.port());
        let r = self.drawn.get();
        // The view may be drawn scaled itself (the canvas's stage).
        let around = port[2] / size[0].max(1.0);
        if r[2] <= 0.0 || around <= 0.0 {
            return (scale, at);
        }
        let now = (r[2] / around / self.view.is.size[0], [(r[0] - port[0]) / around, (r[1] - port[1]) / around]);
        let is_there = (now.0 - scale).abs() * self.view.is.size[0].max(self.view.is.size[1]) < 0.5 && (0..2).all(|i| (now.1[i] - at[i]).abs() < 0.5);
        if is_there { (scale, at) } else { now }
    }

    /// The offset the scrolling has to go to, for the edges to be where they are drawn.
    fn wants(&self) -> Option<[f32; 2]> {
        let (want, offset) = (self.view.offset(), self.scrolled.offset());
        let is_there = (0..2).all(|i| (want[i] - offset[i]).abs() < 0.05);
        (!is_there && self.asked != Some(want)).then_some(want)
    }

    /// Whether it is on the spring, or under two fingers that zoom it.
    fn zooms(&mut self, port: [f32; 4]) -> bool {
        if self.moves_until.is_some_and(|until| Instant::now() >= until || self.drawn(port) == (self.view.scale(), self.view.at())) {
            self.moves_until = None;
        }
        self.moves_until.is_some() || self.view.is_pinched()
    }

    /// What the bars show at `now`: the content as it is drawn, on its way as the last frame drew it.
    /// One that comes to fit keeps a thumb as long as its track until that has faded.
    fn shows(&mut self, port: [f32; 4], now: f64) -> Option<(ScrollPos, bool)> {
        let mut pos = self.pos?;
        let zooms = self.zooms(port);
        let (scale, at) = if self.moves_until.is_some() { self.drawn(port) } else { (self.view.scale(), self.view.at()) };
        (pos.offset, pos.max) = self.view.scroll(scale, at);
        let bar = kit_core::theme::scroll_bar();
        for i in 0..2 {
            let had_one = self.thumbs.told.is_some_and(|told| told.max[i] > LEAST);
            let stays = &mut self.thumbs.stay_until[i];
            if zooms && (pos.max[i] > LEAST || had_one) {
                *stays = now + f64::from(bar.hold + bar.fade_out);
            }
            if pos.max[i] <= LEAST {
                (pos.offset[i], pos.max[i]) = (0.0, if now < *stays { LEAST * 1.02 } else { 0.0 });
            }
            if now >= *stays {
                *stays = 0.0;
            }
        }
        if zooms {
            pos.source = ScrollSource::Direct;
        }
        Some((pos, zooms))
    }
}

/// By whether the window draws them (an off-screen picture has its own), and the node.
static ELEMENTS: LazyLock<Mutex<HashMap<(bool, NodeId), Element>>> = LazyLock::new(Default::default);
/// Changes with each layout that a view asks for, which no version in the tree sees.
static REVISION: AtomicU64 = AtomicU64::new(0);
/// Two fingers scroll, wherever, and have not lifted.
static FINGERS: AtomicBool = AtomicBool::new(false);

thread_local! {
    static PIXEL: Cell<f32> = const { Cell::new(1.0) };
}

fn elements() -> MutexGuard<'static, HashMap<(bool, NodeId), Element>> {
    ELEMENTS.lock().unwrap()
}

fn key(id: NodeId) -> (bool, NodeId) {
    (crate::shape::on_window_thread(), id)
}

pub(crate) fn revision() -> u64 {
    REVISION.load(Ordering::Relaxed)
}

fn lay_out() {
    REVISION.fetch_add(1, Ordering::Relaxed);
}

/// The view being built on this thread draws at `scale` pixels a point.
pub(crate) fn at_scale(scale: f32) {
    PIXEL.set(if scale > 0.0 { 1.0 / scale } else { 1.0 });
}

pub(crate) fn forget_deleted(gone: &[NodeId]) {
    let mut all = elements();
    if !all.is_empty() {
        for id in gone {
            all.remove(&(true, *id));
            due().remove(id);
        }
    }
}

/// The element the content of `n` is built in: what the app changed is taken here, before the box
/// around it is laid out.
pub(crate) fn content(id: NodeId, n: &Node, is: &Zoomable) -> El {
    let mut all = elements();
    let e = all.entry(key(id)).or_insert_with(|| Element::new(&n.key, *is));
    e.key.clone_from(&n.key);
    if e.declared != *is {
        let (was, size) = (e.declared, e.view.is.size);
        e.declared = *is;
        e.view.is = Zoomable { size, ..*is };
        let is_resized = is.size != size;
        if is_resized {
            e.view.content_sized(is.size);
        }
        let is_new = was.zoom != is.zoom;
        let is_echo = is_new && e.telling.is_echo(is.zoom);
        let is_command = is_new && !is_echo && !e.view.zoom().is(is.zoom);
        if is_command {
            e.view.command(is.zoom, None);
            e.scrolled.taken();
            e.telling.moved();
        }
        e.show(if is_resized { Goes::At } else { Goes::Sprung });
        rests(id, if is_command { WAY } else { REST });
    }
    let spring = Spring::new(kit_core::theme::ZOOM_SPRING.0, kit_core::theme::ZOOM_SPRING.1);
    let [w, h] = is.size;
    col()
        .key([&n.key, "-zoom-content"].concat())
        .pin(Some(0.0), Some(0.0), None, None)
        .size(w, h)
        .motion(Spring::NONE)
        .origin(0.0, 0.0)
        .live_scale(e.scale.smooth(spring))
        .live_offset(e.place.smooth(spring))
        .drawn_rect_into(&e.drawn)
}

/// `e`, the scrolling element of `n`, with its content in it.
pub(crate) fn view(e: El, id: NodeId, content: El) -> El {
    let (laid, fix) = {
        let mut all = elements();
        let Some(v) = all.get_mut(&key(id)) else { return e };
        v.built = v.view.laid();
        (v.built, v.fix.clone())
    };
    let sized = el().key("zoom-box").shrink_by(0.0).min_w_frac(1.0).min_h_frac(1.0).motion(Spring::NONE).live_offset(&fix);
    let sized = match laid[0] {
        Some(w) => sized.w(w),
        None => sized.w_full(),
    };
    let sized = match laid[1] {
        Some(h) => sized.h(h),
        None => sized.h_full(),
    };
    // A side with all of the content in view does not stretch either.
    let e = if laid[0].is_none() { e.overscroll_behavior_x(OverscrollBehavior::None) } else { e };
    let e = if laid[1].is_none() { e.overscroll_behavior_y(OverscrollBehavior::None) } else { e };
    let k = key(id);
    e.child(sized.child(content))
        .chain_scroll_offset(move |pos| scrolled(k, &pos))
        .on_scroll_offset_state(move |_: &mut Host, pos: ScrollPos, tx: &mut Tx| {
            if !scrolls_there(k, pos.source, tx) {
                tx.live_only();
            }
        })
        .on_magnify(move |_: &mut Host, m: MagnifyEvent, tx: &mut Tx| {
            if !magnified(k, &m, tx) {
                tx.live_only();
            }
            true
        })
}

/// What scrolls was moved, or laid out: in the frame that draws it, before it is drawn.
fn scrolled(k: (bool, NodeId), pos: &ScrollPos) {
    let mut all = elements();
    let Some(e) = all.get_mut(&k) else { return };
    e.pos = Some(*pos);
    let by = match pos.source {
        ScrollSource::Direct => By::Person,
        ScrollSource::Momentum => By::Glide,
        ScrollSource::EdgeReturn => By::Return,
        _ => By::Layout,
    };
    let was = e.scrolled.offset();
    let (rest, fix) = (e.scrolled.told(pos.offset, pos.max, by, &mut e.view), e.fix.get());
    if rest != [0.0; 2] {
        e.fix.snap([0, 1].map(|i| fix[i] + rest[i]));
    }
    if pos.offset != was && by != By::Layout && e.scrolled.is_theirs() {
        e.asked = None;
        e.is_held = FINGERS.load(Ordering::Relaxed) && by == By::Person;
        e.telling.moved();
        rests(k.1, REST);
    }
    let is_first = !e.view.is_laid_out();
    if e.view.sized(pos.viewport, PIXEL.get()) {
        e.asked = None;
        e.show(Goes::At);
        rests(k.1, if is_first { Duration::ZERO } else { REST });
        lay_out();
    }
}

/// Scrolls to where the content is drawn, which `fix` made up for until now, unless the person
/// scrolls it. Whether its box has another size than it was built with.
fn scrolls_there(k: (bool, NodeId), moved_by: ScrollSource, tx: &mut Tx) -> bool {
    let mut all = elements();
    let Some(e) = all.get_mut(&k) else { return false };
    let is_theirs = e.scrolled.is_theirs() && !matches!(moved_by, ScrollSource::None | ScrollSource::Programmatic);
    if is_theirs || e.is_held || e.view.is_pinched() {
        return false;
    }
    if let Some(to) = e.wants() {
        e.asked = Some(to);
        e.scrolled.asks(to);
        tx.scroll_to_instant(e.key.clone(), to[0], to[1]);
    }
    e.built != e.view.laid()
}

/// Whether fingers scroll, from the window's own events (platform.rs): what scrolls is not told
/// when they lift without moving on.
pub(crate) fn fingers(ev: &WindowEvent) {
    match ev {
        WindowEvent::Wheel { phase: GesturePhase::Began, .. } => FINGERS.store(true, Ordering::Relaxed),
        WindowEvent::Wheel { phase: GesturePhase::Ended, .. } | WindowEvent::PointerLeft { .. } => {
            FINGERS.store(false, Ordering::Relaxed);
            for ((is_window, id), e) in elements().iter_mut() {
                if *is_window && std::mem::take(&mut e.is_held) {
                    rests(*id, REST);
                }
            }
        }
        _ => {}
    }
}

/// A pinch, or Control with the wheel. Whether what scrolls has to be laid out again.
fn magnified(k: (bool, NodeId), m: &MagnifyEvent, tx: &mut Tx) -> bool {
    let port = shared().rects.get(&k.1).map_or([0.0; 4], |r| r.get());
    let mut all = elements();
    let Some(e) = all.get_mut(&k) else { return false };
    if !e.view.is_laid_out() {
        return false;
    }
    let (by, place) = (1.0 + m.delta, [m.x, m.y]);
    if m.wheel {
        tx.stop_scroll(e.key.clone());
        e.view.command(Zoom::Scale(e.view.scale() * by), Some(place));
        e.scrolled.taken();
        e.telling.moved();
        e.asked = None;
        e.show(Goes::Sprung);
        rests(k.1, WAY);
        lay_out();
        return true;
    }
    if !e.view.is_pinched() {
        if m.phase == GesturePhase::Ended {
            return false;
        }
        // What glides, or comes back from an edge, stops where it is drawn.
        let (scale, at) = e.drawn(port);
        tx.stop_scroll(e.key.clone());
        e.view.pinch(place, scale, at);
        e.scrolled.taken();
        e.telling.moved();
        e.is_held = false;
        due().remove(&k.1);
    }
    if m.phase != GesturePhase::Ended {
        e.view.pinched(by, place);
        e.show(Goes::At);
        return false;
    }
    let drawn = (e.view.scale(), e.view.at());
    e.view.let_go(place);
    e.scrolled.taken();
    e.asked = None;
    // From past a limit or an edge. Under a pixel, to a whole one, is no way to wait for.
    let far = [0, 1].map(|i| (drawn.1[i] - e.view.at()[i]).abs());
    let comes_back = drawn.0 != e.view.scale() || far.iter().any(|d| *d > PIXEL.get());
    e.show(Goes::LetGo);
    if !comes_back {
        e.moves_until = None;
    }
    rests(k.1, if comes_back { WAY } else { REST });
    lay_out();
    true
}

/// A command of the app's. What glides, or comes back from an edge, stops for it.
pub(crate) fn command(id: NodeId, zoom: Zoom, about: Option<[f32; 2]>, tx: &mut Tx) {
    let mut all = elements();
    let Some(e) = all.get_mut(&(true, id)) else { return };
    e.commands += 1;
    e.telling.moved();
    tx.stop_scroll(e.key.clone());
    e.view.command(zoom, about);
    e.scrolled.taken();
    e.asked = None;
    e.show(Goes::Sprung);
    rests(id, WAY);
    lay_out();
}

/// Where a view is going, or stands: what the app counts a step from.
pub(crate) fn target(id: NodeId) -> Value {
    let all = elements();
    let Some(e) = all.get(&(true, id)) else { return Value::Null };
    json!({"zoom": e.view.zoom(), "scale": e.view.scale(), "fit": e.view.resolve(Zoom::FIT), "commands": e.commands})
}

/// Nothing has moved a view for its time: the app is told ([`Telling`]). Whether it has to be laid
/// out again.
fn rested(id: NodeId, tx: &mut Tx) -> bool {
    {
        let mut all = elements();
        let Some(e) = all.get_mut(&(true, id)) else { return false };
        if e.is_held || e.view.is_pinched() || !e.view.is_laid_out() {
            return false;
        }
        if e.view.comes_to_rest() {
            e.mended += 1;
            e.show(Goes::Sprung);
            rests(id, WAY);
            return false;
        }
        // Before the sum of many commands costs it its fractions.
        if e.fix.get().iter().any(|fix| fix.abs() > 4096.0) {
            e.fix.snap([0.0; 2]);
            e.show(Goes::At);
        }
        let shown = e.view.shown();
        if let Some(shown) = e.telling.rested(shown) {
            crate::emit(Event::Zoomed { id, shown });
        }
    }
    scrolls_there((true, id), ScrollSource::None, tx)
}

// ---------------------------------------------------------------------------------------------
// Its bars

/// `area`, the wrapper of node `id`'s scrolling element with its bars, for a view that zooms: the
/// bars follow what is drawn.
pub(crate) fn follow_drawn(mut area: El, id: NodeId) -> El {
    let k = key(id);
    if let Some(viewport) = area.children.pop() {
        area.children.push(viewport.bind_path(move |_, patch| {
            if let Some(bars) = patch.scroll_chrome.take() {
                patch.scroll_chrome = Some(Rc::new(Bars { k, bars }));
            }
        }));
    }
    area
}

/// The bars' own driver, told where the content is drawn instead of what is scrolled: when that
/// changes, and in each frame of a zoom, which shows them as scrolling does.
struct Bars {
    k: (bool, NodeId),
    bars: Rc<dyn ScrollChromeDriver>,
}

impl Bars {
    /// Tells them, when something is `told` (whether by scrolling, and at once) or a zoom goes on.
    fn follow(&self, told: Option<(bool, bool)>, now: f64) -> bool {
        let port = shared().rects.get(&self.k.1).map_or([0.0; 4], |r| r.get());
        let (pos, zooms) = {
            let mut all = elements();
            let Some(e) = all.get_mut(&self.k) else { return false };
            // At rest there is nothing to follow, but for a bar that has faded.
            let is_due = e.moves_until.is_some() || e.view.is_pinched() || e.thumbs.stay_until.iter().any(|until| *until > 0.0 && now >= *until);
            if told.is_none() && !is_due {
                return false;
            }
            let Some((pos, zooms)) = e.shows(port, now) else { return false };
            let is_new = e.thumbs.told.replace(pos).is_none_or(|was| was.offset != pos.offset || was.max != pos.max);
            if told.is_none() && !is_new {
                return false;
            }
            (pos, zooms)
        };
        let (scrolled, instant) = told.unwrap_or_default();
        let outer = SCROLL_WATCH_STATE.get();
        if zooms || told.is_none() {
            SCROLL_WATCH_STATE.set((zooms, instant, now));
        }
        self.bars.on_normal_scroll(pos, scrolled || zooms, instant, now);
        SCROLL_WATCH_STATE.set(outer);
        true
    }
}

impl ScrollChromeDriver for Bars {
    fn on_normal_scroll(&self, _: ScrollPos, scrolled: bool, instant: bool, now: f64) {
        self.follow(Some((scrolled, instant)), now);
    }

    fn project_kept_scroll(&self, _: ScrollPos) -> bool {
        let pos = elements().get(&self.k).and_then(|e| e.thumbs.told);
        pos.is_some_and(|pos| self.bars.project_kept_scroll(pos))
    }

    fn on_gesture_end(&self, now: f64) {
        self.bars.on_gesture_end(now);
    }

    fn snapshot_vertical_native(&self, _: f64) -> Option<VerticalNativeBarSnapshot> {
        None
    }

    fn vertical_thumb_metrics(&self, now: f64) -> Option<(f32, f32, f32)> {
        self.bars.vertical_thumb_metrics(now)
    }

    fn commit_pose_scroll(&self, at: ScrollPos, slot: [f32; 4], thumb: [f32; 4], overlay: bool, now: f64) {
        self.bars.commit_pose_scroll(at, slot, thumb, overlay, now);
    }

    fn post_pose_hold_wake_at(&self, now: f64) -> Option<f64> {
        self.bars.post_pose_hold_wake_at(now)
    }

    /// Called in each frame, before it is drawn.
    fn poll_expired_pose_hold(&self, now: f64) -> bool {
        let has_followed = self.follow(None, now);
        self.bars.poll_expired_pose_hold(now) || has_followed
    }
}

// ---------------------------------------------------------------------------------------------
// When it is at rest

static DUE: LazyLock<(Mutex<HashMap<NodeId, Instant>>, Condvar)> = LazyLock::new(|| {
    let _ = std::thread::Builder::new().name("kit-zoom-rest".into()).spawn(wait);
    Default::default()
});

fn due() -> MutexGuard<'static, HashMap<NodeId, Instant>> {
    DUE.0.lock().unwrap()
}

/// The view `id` is at rest once `after` has gone by, unless it moves again.
fn rests(id: NodeId, after: Duration) {
    if !crate::shape::on_window_thread() {
        return;
    }
    let at = Instant::now() + after;
    let mut all = due();
    let when = all.entry(id).or_insert(at);
    *when = at.max(*when);
    DUE.1.notify_one();
}

fn wait() {
    let mut all = DUE.0.lock().unwrap();
    loop {
        let now = Instant::now();
        let ready: Vec<NodeId> = all.iter().filter(|(_, at)| **at <= now).map(|(id, _)| *id).collect();
        if let Some(handle) = crate::HANDLE.get() {
            for id in &ready {
                all.remove(id);
                let id = *id;
                handle.update_where(
                    move |tree| tree.nodes.contains_key(&id).then_some(id),
                    move |_, tx| rested(id, tx),
                );
            }
        }
        all = match all.values().min().copied() {
            Some(next) => DUE.1.wait_timeout(all, next.saturating_duration_since(now).max(Duration::from_millis(1))).unwrap().0,
            None => DUE.1.wait(all).unwrap(),
        };
    }
}

/// Each view as the frame just drawn shows it, for the recorder of frames (scroll_record.rs): the
/// content's rectangle, the view's and its bars' thumbs as the renderer drew them (each with its
/// opacity, the one down the side first), and what is scrolled.
pub(crate) fn recorded(rt: &rune::Runtime<Host>) -> Vec<Value> {
    let sh = shared();
    let all = elements();
    let shown: Vec<_> = all.iter().filter(|((is_window, _), _)| *is_window).collect();
    if shown.is_empty() {
        return Vec::new();
    }
    let drawn = rt.elements();
    let thumb = |key: &str, bar: &str| {
        let ends = [&crate::scroll_bar::area_key(key), "/", bar, "/thumb-slot"].concat();
        drawn.iter().find(|d| d.path.ends_with(&ends)).map(|d| json!([d.rect, d.opacity * d.layer_opacity]))
    };
    shown
        .into_iter()
        .map(|((_, id), e)| {
            json!({"key": e.key, "content": e.drawn.get(), "view": sh.rects.get(id).map(|r| r.get()), "offset": e.scrolled.offset(),
                "pinched": e.view.is_pinched(), "scale": e.view.scale(), "at": e.view.at(), "fix": e.fix.get(), "source": e.pos.map(|p| format!("{:?}", p.source)), "mended": e.mended,
                "bars": [thumb(&e.key, "scroll-bar"), thumb(&e.key, "scroll-bar-x")]})
        })
        .collect()
}
