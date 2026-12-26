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
//! the spring, and `fix` takes up each jump of the offset that the person did not make (a new
//! layout, a scroll asked for here), so that when each lands changes nothing that is drawn. What
//! the person scrolls is left in, and moves it at once, also while a command is on its way.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Condvar, LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use kit_core::NodeId;
use kit_core::protocol::Event;
use kit_core::tree::Node;
use kit_core::zoom_view::{Telling, View, Zoom, Zoomable};
use rune::{El, GesturePhase, Live, MagnifyEvent, OverscrollBehavior, ScrollPos, ScrollSource, Spring, Tx, WindowEvent, col, el};
use serde_json::{Value, json};

use crate::live::shared;
use crate::view::Host;

/// How long nothing has moved when the view is at rest, and how long a command's way takes:
/// the spring's own rest, 1.5 times its duration (kit/docs/motion.md).
const REST: Duration = Duration::from_millis(150);
const WAY: Duration = Duration::from_millis(480);

struct Element {
    declared: Zoomable,
    key: String,
    view: View,
    scale: Live<f32>,
    place: Live<[f32; 2]>,
    fix: Live<[f32; 2]>,
    /// What is scrolled, as last told, and what moved it.
    offset: [f32; 2],
    source: ScrollSource,
    /// The offset last asked for, so that one the renderer gives otherwise is not asked for again.
    asked: Option<[f32; 2]>,
    /// The content as last drawn, in window points.
    drawn: Live<[f32; 4]>,
    /// Two fingers pan it, or rest on it since they did.
    is_held: bool,
    /// How many commands of the app's were carried out.
    commands: u64,
    telling: Telling,
    /// The size its box was last built with ([`View::laid`]).
    built: [Option<f32>; 2],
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
            offset: [0.0; 2],
            source: ScrollSource::None,
            asked: None,
            drawn: Live::new([0.0; 4]),
            is_held: false,
            commands: 0,
            telling: Telling::default(),
            built: [None; 2],
        }
    }

    /// Draws the view where it is: at once, or on the spring from where it is drawn.
    fn show(&self, is_moving: bool) {
        let (at, fix) = (self.view.at(), self.fix.get());
        let place = [0, 1].map(|i| at[i] - fix[i] + self.offset[i]);
        if is_moving {
            self.scale.set(self.view.scale());
            self.place.set(place);
        } else {
            self.scale.snap(self.view.scale());
            self.place.snap(place);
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
        let want = self.view.offset();
        let is_there = (0..2).all(|i| (want[i] - self.offset[i]).abs() < 0.05);
        (!is_there && self.asked != Some(want)).then_some(want)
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
            e.telling.moved();
        }
        e.show(!is_resized);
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
            let is_ours = matches!(pos.source, ScrollSource::None | ScrollSource::Programmatic);
            if !(is_ours && scrolls_there(k, tx)) {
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
    let by = [0, 1].map(|i| pos.offset[i] - e.offset[i]);
    (e.offset, e.source) = (pos.offset, pos.source);
    if by != [0.0; 2] {
        if matches!(pos.source, ScrollSource::None | ScrollSource::Programmatic) {
            let fix = e.fix.get();
            e.fix.snap([0, 1].map(|i| fix[i] + by[i]));
        } else {
            e.view.panned(by.map(|d| -d));
            e.asked = None;
            e.is_held = FINGERS.load(Ordering::Relaxed) && pos.source == ScrollSource::Direct;
            e.telling.moved();
            rests(k.1, REST);
        }
    }
    let is_first = !e.view.is_laid_out();
    if e.view.sized(pos.viewport, PIXEL.get()) {
        e.asked = None;
        e.show(false);
        rests(k.1, if is_first { Duration::ZERO } else { REST });
        lay_out();
    }
}

/// Scrolls to where the content is drawn, which `fix` made up for until now. Whether its box has
/// another size than it was built with.
fn scrolls_there(k: (bool, NodeId), tx: &mut Tx) -> bool {
    let mut all = elements();
    let Some(e) = all.get_mut(&k) else { return false };
    if e.is_held || e.view.is_pinched() {
        return false;
    }
    if let Some(to) = e.wants() {
        e.asked = Some(to);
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
        e.view.command(Zoom::Scale(e.view.scale() * by), Some(place));
        e.telling.moved();
        e.asked = None;
        e.show(true);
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
        e.telling.moved();
        e.is_held = false;
        due().remove(&k.1);
    }
    if m.phase != GesturePhase::Ended {
        e.view.pinched(by, place);
        e.show(false);
        return false;
    }
    let drawn = (e.view.scale(), e.view.at());
    e.view.let_go(place);
    e.asked = None;
    // From past a limit or an edge. Under a pixel, to a whole one, is no way to wait for.
    let far = [0, 1].map(|i| (drawn.1[i] - e.view.at()[i]).abs());
    let comes_back = drawn.0 != e.view.scale() || far.iter().any(|d| *d > PIXEL.get());
    e.show(true);
    rests(k.1, if comes_back { WAY } else { REST });
    lay_out();
    true
}

/// A command of the app's.
pub(crate) fn command(id: NodeId, zoom: Zoom, about: Option<[f32; 2]>) {
    let mut all = elements();
    let Some(e) = all.get_mut(&(true, id)) else { return };
    e.commands += 1;
    e.telling.moved();
    e.view.command(zoom, about);
    e.asked = None;
    e.show(true);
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
        let shown = e.view.shown();
        if let Some(shown) = e.telling.rested(shown) {
            crate::emit(Event::Zoomed { id, shown });
        }
    }
    scrolls_there((true, id), tx)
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
            json!({"key": e.key, "content": e.drawn.get(), "view": sh.rects.get(id).map(|r| r.get()), "offset": e.offset,
                "pinched": e.view.is_pinched(), "scale": e.view.scale(), "at": e.view.at(), "fix": e.fix.get(), "source": format!("{:?}", e.source),
                "bars": [thumb(&e.key, "scroll-bar"), thumb(&e.key, "scroll-bar-x")]})
        })
        .collect()
}
