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
//! The content is drawn at `place - offset`: `offset` is what is scrolled, and `place` is set for
//! each frame and takes up each movement of the offset that the person did not make (a new layout, a
//! scroll asked for here), so that when each lands changes nothing that is drawn. What the person
//! scrolls is left in, and moves it at once, also while a command is on its way. Which is which is
//! [`Scrolled`]'s to say.
//!
//! The content's own element takes all of it, never one around it: for scaled content in an element
//! that is drawn off its place by a part of a pixel, the renderer paints another rectangle than it
//! reports (kit/patches/rune/proposed/scaled-in-an-offset.patch).
//!
//! A way to another scale or place is stepped here, a frame at a time ([`step`]), and not sprung by
//! the renderer: it springs scale and place each on its own, and the straight line between two
//! places within the bounds leaves them where a side comes to fit ([`View::drawn`]).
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

/// How long nothing has moved when the view is at rest, and how long a way takes: the spring's
/// own rest, 1.5 times its duration (kit/docs/motion.md).
const REST: Duration = Duration::from_millis(150);
const WAY: Duration = Duration::from_millis(480);
/// The spring's duration from where fingers that pinched let go: as long as the Mac's Preview takes to
/// bring a picture back, a quarter of a second but for what is not seen of it (T1118).
const LET_GO: f32 = 0.26;
/// How far a way has gone in its first frame, the one that begins it.
const FIRST: Duration = Duration::from_millis(8);
/// How far content has to go past the view for a bar to be drawn (the renderer's).
const LEAST: f32 = 0.5;

struct Element {
    declared: Zoomable,
    key: String,
    view: View,
    scale: Live<f32>,
    place: Live<[f32; 2]>,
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
    /// How many pinches took it: for the recorder.
    pinches: u32,
    /// How many commands of the app's were carried out.
    commands: u64,
    telling: Telling,
    /// The size its box was last built with ([`View::laid`]).
    built: [Option<f32>; 2],
    /// When it set off, while it is on its way, and how much of the way was left as last drawn.
    since: Option<Instant>,
    spring: f32,
    left: f32,
    thumbs: Thumbs,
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
            scrolled: Scrolled::default(),
            pos: None,
            asked: None,
            drawn: Live::new([0.0; 4]),
            is_held: false,
            mended: 0,
            pinches: 0,
            commands: 0,
            telling: Telling::default(),
            built: [None; 2],
            since: None,
            spring: 0.0,
            left: 0.0,
            thumbs: Thumbs::default(),
        }
    }

    /// The scale and the place it is drawn at, from the view's corner.
    fn now(&self) -> (f32, [f32; 2]) {
        self.view.drawn(self.left)
    }

    /// Draws it. The renderer is told where each frame has it, and springs nothing: scale and
    /// place run apart there, and between two places within the bounds is not always within them.
    fn draw(&mut self) {
        let ((scale, at), offset) = (self.now(), self.scrolled.offset());
        self.scale.snap(scale);
        self.place.snap([0, 1].map(|i| at[i] + offset[i]));
    }

    /// Draws the view where it is, at once: under the fingers, or laid out anew.
    fn show(&mut self) {
        (self.since, self.left) = (None, 0.0);
        self.view.arrive();
        self.draw();
    }

    /// Goes from `from`, as drawn, to where the view is, on the spring.
    fn go(&mut self, from: (f32, [f32; 2])) {
        self.go_on(kit_core::theme::ZOOM_SPRING.0 as f32, from);
    }

    fn go_on(&mut self, spring: f32, from: (f32, [f32; 2])) {
        if !crate::shape::on_window_thread() || crate::paint::is_motion_reduced() {
            return self.show();
        }
        self.view.set_off(from);
        self.spring = spring;
        self.since = Some(Instant::now().checked_sub(FIRST).unwrap_or_else(Instant::now));
        self.step();
    }

    /// The next frame of its way.
    fn step(&mut self) {
        let Some(since) = self.since else { return };
        self.left = left(self.spring, since.elapsed());
        if self.left == 0.0 {
            self.since = None;
            self.view.arrive();
        }
        self.draw();
    }

    /// The offset the scrolling has to go to, for the edges to be where they are drawn.
    fn wants(&self) -> Option<[f32; 2]> {
        let (want, offset) = (self.view.offset(), self.scrolled.offset());
        let is_there = (0..2).all(|i| (want[i] - offset[i]).abs() < 0.05);
        (!is_there && self.asked != Some(want)).then_some(want)
    }

    /// Whether it is on the spring, or under two fingers that zoom it.
    fn zooms(&self) -> bool {
        self.since.is_some() || self.view.is_pinched()
    }

    /// What the bars show at `now`: the content as it is drawn, on its way as the last frame drew it.
    /// One that comes to fit keeps a thumb as long as its track until that has faded.
    fn shows(&mut self, now: f64) -> Option<(ScrollPos, bool)> {
        let mut pos = self.pos?;
        let zooms = self.zooms();
        let (scale, at) = self.now();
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

/// How much of a way is left after `gone`: a critically damped spring's of this duration, in seconds,
/// and none once that is under half a thousandth.
fn left(spring: f32, gone: Duration) -> f32 {
    let turns = std::f32::consts::TAU / spring * gone.as_secs_f32();
    let left = (1.0 + turns) * (-turns).exp();
    if left < 5e-4 { 0.0 } else { left }
}

/// The next frame of each view on its way, once one is drawn (platform.rs).
pub(crate) fn step() {
    let port = shared();
    for ((is_window, id), e) in elements().iter_mut() {
        if *is_window {
            // The frame just drawn, before the next one is set.
            trace(json!({"k": "frame", "id": format!("{id:?}"), "content": e.drawn.get(), "view": port.rects.get(id).map(|r| r.get()),
                "offset": e.scrolled.offset(), "scale": e.view.scale(), "at": e.view.at(), "left": e.left,
                "pinched": e.view.is_pinched(), "source": e.pos.map(|p| format!("{:?}", p.source))}));
            e.step();
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The last gestures, for a person who saw a jump (T1118): a prototype's, out before it lands.

/// How far back it goes.
const TRACE_KEPT: Duration = Duration::from_secs(15);
static TRACE: Mutex<std::collections::VecDeque<(Instant, String)>> = Mutex::new(std::collections::VecDeque::new());
static TRACE_FROM: LazyLock<Instant> = LazyLock::new(Instant::now);

fn trace(mut line: Value) {
    let from = *TRACE_FROM;
    let now = Instant::now();
    line["t"] = json!(now.duration_since(from).as_secs_f64());
    let mut all = TRACE.lock().unwrap();
    all.push_back((now, line.to_string()));
    while all.front().is_some_and(|(at, _)| now.duration_since(*at) > TRACE_KEPT) {
        all.pop_front();
    }
}

/// Writes what is kept into the repository's `build/` (of the folder the app was started in, or
/// one above it).
fn write_trace() {
    let lines: Vec<String> = TRACE.lock().unwrap().iter().map(|(_, l)| l.clone()).collect();
    let here = std::env::current_dir().unwrap_or_default();
    let root = here.ancestors().find(|a| a.join("kit/Cargo.toml").is_file()).unwrap_or(&here);
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let file = root.join(format!("build/zoom-trace-{secs}.jsonl"));
    let wrote = std::fs::create_dir_all(root.join("build")).and_then(|()| std::fs::write(&file, lines.join("\n")));
    eprintln!("zoom trace: {} lines to {}: {wrote:?}", lines.len(), file.display());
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
        let (from, to) = (e.now(), (e.view.scale(), e.view.at()));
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
        if is_resized {
            e.show();
        } else if (e.view.scale(), e.view.at()) != to {
            e.go(from);
        }
        rests(id, if is_command { WAY } else { REST });
    }
    let [w, h] = is.size;
    col()
        .key([&n.key, "-zoom-content"].concat())
        .pin(Some(0.0), Some(0.0), None, None)
        .size(w, h)
        .motion(Spring::NONE)
        .origin(0.0, 0.0)
        .live_scale(&e.scale)
        .live_offset(&e.place)
        .drawn_rect_into(&e.drawn)
}

/// `e`, the scrolling element of `n`, with its content in it.
pub(crate) fn view(e: El, id: NodeId, content: El) -> El {
    let laid = {
        let mut all = elements();
        let Some(v) = all.get_mut(&key(id)) else { return e };
        v.built = v.view.laid();
        v.built
    };
    let sized = el().key("zoom-box").shrink_by(0.0).min_w_frac(1.0).min_h_frac(1.0).motion(Spring::NONE);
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
    let (rest, place) = (e.scrolled.told(pos.offset, pos.max, by, &mut e.view), e.place.get());
    if rest != [0.0; 2] {
        e.place.snap([0, 1].map(|i| place[i] + rest[i]));
    }
    // What holds it within its bounds on its way holds what they pan too, in this frame.
    if e.since.is_some() {
        e.draw();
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
        e.show();
        rests(k.1, if is_first { Duration::ZERO } else { REST });
        lay_out();
    }
}

/// Scrolls to where the content is drawn, which `place` made up for until now, unless a glide, a return
/// or the wheel moves it, which that would end. Fingers that pan it go on from there, and have to:
/// until then the edges they meet are not the content's. Whether its box has another size than it was
/// built with.
fn scrolls_there(k: (bool, NodeId), moved_by: ScrollSource, tx: &mut Tx) -> bool {
    let mut all = elements();
    let Some(e) = all.get_mut(&k) else { return false };
    let is_theirs = e.scrolled.is_theirs() && !matches!(moved_by, ScrollSource::None | ScrollSource::Programmatic);
    if (is_theirs && !e.is_held) || e.view.is_pinched() {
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
        WindowEvent::Key(k) if k.pressed && !k.repeat && format!("{:?}", k.physical_key) == "Code(KeyJ)" => write_trace(),
        _ => {}
    }
    if let WindowEvent::Wheel { delta, phase, .. } = ev {
        trace(json!({"k": "wheel", "delta": format!("{delta:?}"), "phase": format!("{phase:?}")}));
    }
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
    let mut all = elements();
    let Some(e) = all.get_mut(&k) else { return false };
    if !e.view.is_laid_out() {
        return false;
    }
    trace(json!({"k": "magnify", "delta": m.delta, "phase": format!("{:?}", m.phase), "wheel": m.wheel, "place": [m.x, m.y]}));
    let (by, place) = (1.0 + m.delta, [m.x, m.y]);
    if m.wheel {
        tx.stop_scroll(e.key.clone());
        let from = e.now();
        e.view.command(Zoom::Scale(e.view.scale() * by), Some(place));
        e.scrolled.taken();
        e.telling.moved();
        e.asked = None;
        e.go(from);
        rests(k.1, WAY);
        lay_out();
        return true;
    }
    if !e.view.is_pinched() {
        if m.phase == GesturePhase::Ended {
            return false;
        }
        // What glides, or comes back from an edge, stops where it is drawn.
        let (scale, at) = e.now();
        tx.stop_scroll(e.key.clone());
        e.view.pinch(place, scale, at);
        e.pinches += 1;
        e.scrolled.taken();
        e.telling.moved();
        e.is_held = false;
        due().remove(&k.1);
    }
    // The lift has the last of the movement with it (on macOS; none elsewhere).
    e.view.pinched(by, place);
    if m.phase != GesturePhase::Ended {
        e.show();
        return false;
    }
    let drawn = (e.view.scale(), e.view.at());
    e.view.let_go(place);
    e.scrolled.taken();
    e.asked = None;
    // From where the fingers had it. Under a pixel, to a whole one, is no way to wait for.
    let far = [0, 1].map(|i| (drawn.1[i] - e.view.at()[i]).abs());
    let comes_back = drawn.0 != e.view.scale() || far.iter().any(|d| *d > PIXEL.get());
    if comes_back {
        e.go_on(LET_GO, drawn);
    } else {
        e.show();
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
    trace(json!({"k": "command", "zoom": zoom, "about": about}));
    e.telling.moved();
    tx.stop_scroll(e.key.clone());
    let from = e.now();
    e.view.command(zoom, about);
    e.scrolled.taken();
    e.asked = None;
    e.go(from);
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
        // Where no frame was drawn for it (the window is hidden), it is there now.
        e.step();
        let from = e.now();
        if e.view.comes_to_rest() {
            e.mended += 1;
            e.go(from);
            rests(id, WAY);
            return false;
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
        let (pos, zooms) = {
            let mut all = elements();
            let Some(e) = all.get_mut(&self.k) else { return false };
            // At rest there is nothing to follow, but for a bar that has faded.
            let is_due = e.since.is_some() || e.view.is_pinched() || e.thumbs.stay_until.iter().any(|until| *until > 0.0 && now >= *until);
            if told.is_none() && !is_due {
                return false;
            }
            let Some((pos, zooms)) = e.shows(now) else { return false };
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
                "pinched": e.view.is_pinched(), "scale": e.view.scale(), "at": e.view.at(), "source": e.pos.map(|p| format!("{:?}", p.source)), "mended": e.mended, "pinches": e.pinches, "commands": e.commands,
                "bars": [thumb(&e.key, "scroll-bar"), thumb(&e.key, "scroll-bar-x")]})
        })
        .collect()
}
