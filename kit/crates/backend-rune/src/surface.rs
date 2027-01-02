//! Surface elements (`kit_core::surface`) drawn with Rune's native surfaces, the path its video
//! player uses: a frame is a GPU texture the renderer samples while it draws the element, so
//! clipping, corner radii (continuous ones too), opacity, transforms and whatever is drawn
//! above all apply as to an image. A new frame wakes the window and repaints; it re-runs no
//! view.
//!
//! Frames, per platform:
//! - macOS: the producer's IOSurface is sampled in place, with no copy. It is lent only for the
//!   call, so the backend marks it in use (`IOSurfaceIncrementUseCount`) until the renderer has
//!   finished reading it; a producer that recycles buffers by that count (Chromium's frame pools
//!   do) leaves it alone meanwhile. `KIT_SURFACE_COPY=1` copies each frame into a buffer of the
//!   renderer's own instead (one GPU blit), for producers that don't.
//! - Linux: the renderer imports the dmabuf on its Vulkan device. A frame of one plane in a
//!   format and modifier it can sample is drawn straight from the producer's buffer, with no
//!   copy, and it holds the buffer until the next frame replaces it; others are copied into a
//!   pool of its own when first drawn. Either way the buffer is read after `present` has
//!   returned: until the frame's `Lent` is dropped. A producer that lends it for the call only (the
//!   Embedded Framework) may write into it while we still read (docs/proposals/web-view-frames.md).
//! - Anywhere: pixels in memory are uploaded.
//!
//! A producer of pictures alone ([`SurfaceClient::is_picture_only`], a video): each frame is scaled
//! whole into the element's box, in its proportions and in the middle. Every other producer:
//!
//! Resizing: the element draws the frame at one texel per device pixel from its top-left
//! corner, never scaled. While the producer catches up with a new size, a frame smaller than
//! the element leaves the element's background showing at the right and bottom, and a larger
//! one is cropped: the page never stretches and then jumps.
//!
//! The renderer tells a listener its box by the listener's key, and again only when the box moves.
//! A surface that takes the key and the box of another (an element's new source, or a new element
//! under the same test id) would be told nothing, so what listens is a child of its own over the
//! whole box, whose key names the element and the source: a new surface is told by its own first
//! layout, once, as the box is then (T688).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::collections::{HashMap, VecDeque};
use std::time::Instant;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Once, OnceLock, Weak};

use kit_core::NodeId;
use kit_core::protocol::{Event, Kind};
use kit_core::surface::{self as ks, Alpha, Caret, CursorPicture, Form, Frame, FrameHandle, Input, Layer, Lent, Part, SurfaceClient, SurfaceHold, SurfaceHost, SurfaceSize};
use rune::native_surface::{ByteFrame, ColorInfo, Format, Matrix, Orient};
use rune::{Align, CursorImage, El, Ime, ImePurpose, NativeSurface, SampleAspect, SurfaceFit, Tx, VideoFrame, el};

use crate::{HANDLE, emit};
use crate::view::Host;

/// Whose the stroke of the fingers over a surface is.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Stroke {
    /// The producer's: also one that began nowhere.
    #[default]
    Producers,
    /// Begun, and not moved yet.
    Unmoved,
    /// What is around the element has it.
    Free,
}

/// The producer's own picture as the pointer ([`SurfaceHold::cursor_picture`]). It is the arrow unless the whole
/// of it lies over the surface, with nothing of ours in the way ([`RuneSurface::judge`]).
#[derive(Clone, Copy, PartialEq)]
struct Pointing {
    image: CursorImage,
    /// In points.
    size: [f32; 2],
    hot: [f32; 2],
}

/// Where the pointer was last heard of over the element: in the window, in the element, and the element's size.
#[derive(Clone, Copy)]
struct Place {
    window: [f32; 2],
    at: [f32; 2],
    size: [f32; 2],
}

/// The most that the points looked at in a picture's box lie apart, in points.
const APART: f32 = 12.0;

/// What is drawn over the whole window and shows nothing of itself: the overlays' layer, whose open overlays are
/// refused by name.
const SEE_THROUGH: [&str; 1] = ["kit-overlays"];

#[derive(Default)]
struct State {
    stroke: Stroke,
    client: Option<Arc<dyn SurfaceClient>>,
    /// [`SurfaceClient::is_picture_only`] of the last producer that had the surface: its picture stays.
    is_picture_only: bool,
    popup: Option<[f32; 4]>,
    cursor: ks::Cursor,
    pointing: Option<Pointing>,
    /// Where the pointer is, and whether the picture's box there lies wholly over the surface.
    place: Option<Place>,
    is_inside: bool,
    /// The keys of this surface's own box and caret, as its element was last built.
    keys: [String; 2],
    /// A press of ours is being dragged, so its moves say where the pointer is.
    is_dragged: bool,
    /// Which look at the box is the newest: the answers of an older one are left.
    look: u64,
    /// The element's rect in the window as last laid out.
    rect: Option<[f32; 4]>,
    caret: Option<Caret>,
    has_keyboard: bool,
    /// The presses that the producer may yet say it had no use for, the oldest first.
    pressed: VecDeque<Press>,
    presses: u64,
    /// The producer's page does not answer.
    is_silent: bool,
    /// The press that was left to the window, while the key is held: the producer hears nothing of it.
    withheld: Option<Pressed>,
    /// The modifier keys that the producer was told are down, by the kernel's numbers (Linux).
    modifiers: Vec<u32>,
    /// Text that an input method makes is in the producer and not yet written.
    is_composing: bool,
    /// That text is gone, and the producer has not been told yet ([`RuneSurface::gives_up`]).
    has_given_up: bool,
    size: Option<SurfaceSize>,
    /// The last run of presses began with the one that brought the window forward, which the producer
    /// never had: its counts are one less.
    is_after_activation: bool,
    frames: u64,
    /// When each recent frame was presented to us, by frame id (for [`FrameStats`]).
    arrived: std::collections::VecDeque<(u64, std::time::Instant)>,
    stats: FrameStats,
}

/// Frame-path timings of one surface, for measurements: from the producer handing a frame
/// over to the renderer submitting, and the GPU completing, the frame that first draws it.
#[derive(Clone, Default, Debug)]
pub struct FrameStats {
    pub presented: u64,
    /// Milliseconds, one entry per frame drawn (the most recent 4096).
    pub to_submit_ms: Vec<f64>,
    /// Until the window began the drawing that shows it, and how long that drawing waited for a
    /// buffer of the screen's (Linux; the renderer tells of its stages only where it is asked to).
    pub to_draw_ms: Vec<f64>,
    pub buffer_wait_ms: Vec<f64>,
    pub to_complete_ms: Vec<f64>,
    /// Time spent inside `present` (the copy, when copying), milliseconds.
    pub present_ms: Vec<f64>,
}

/// No composition any more.
const NOTHING: Input = Input::Compose { text: String::new(), cursor: 0, parts: Vec::new() };

/// The drawing that runs now, or the last one: when it began, and its wait for a buffer.
static DRAWING: Mutex<Option<Drawing>> = Mutex::new(None);

#[derive(Clone, Copy)]
struct Drawing {
    began: std::time::Instant,
    waits_since: Option<std::time::Instant>,
    waited: std::time::Duration,
}

/// A window's drawing goes from one stage to the next (platform.rs), before the surfaces hear of its submit.
pub(crate) fn frame_stage(e: &rune::FrameStageEvent) {
    use rune::{FrameStage, StageBoundary};
    if !matches!(e.stage(), FrameStage::Redraw | FrameStage::Acquire) {
        return;
    }
    let mut drawing = DRAWING.lock().unwrap();
    match (e.stage(), e.boundary(), &mut *drawing) {
        (FrameStage::Redraw, StageBoundary::Begin, d) => *d = Some(Drawing { began: e.at(), waits_since: None, waited: Default::default() }),
        (FrameStage::Acquire, StageBoundary::Begin, Some(d)) => d.waits_since = Some(e.at()),
        (FrameStage::Acquire, _, Some(d)) => d.waited += d.waits_since.take().map_or(Default::default(), |t| e.at() - t),
        _ => {}
    }
}

pub struct RuneSurface {
    name: String,
    /// Moves when what is drawn here is another document, or another producer's: what was on its way to the
    /// one before stops (surface_glide.rs).
    pub(crate) document: AtomicU64,
    main: NativeSurface,
    popup: NativeSurface,
    /// Whose the surface is: the number of the hold that may put something on it, 0 for nobody. Held while it
    /// does, so that nothing comes after it has ended.
    ///
    /// The order of the locks: this one, then the producer's own (a frame's [`Lent`] goes back to it), then
    /// `state`. So a client is told of a size or an input with none of ours held, as it may call its hold.
    holder: Mutex<u64>,
    state: Mutex<State>,
    /// Whether a rebuild waits for the drawing thread.
    is_rebuilding: Arc<AtomicBool>,
}

fn registry() -> &'static Mutex<HashMap<String, Arc<RuneSurface>>> {
    static R: OnceLock<Mutex<HashMap<String, Arc<RuneSurface>>>> = OnceLock::new();
    R.get_or_init(Default::default)
}

/// The surface named `name`, made on first use (by the element or by its producer, whichever
/// comes first).
pub fn get(name: &str) -> Arc<RuneSurface> {
    registry()
        .lock()
        .unwrap()
        .entry(name.to_string())
        .or_insert_with(|| {
            let s = RuneSurface {
                name: name.to_string(),
                main: NativeSurface::new(),
                popup: NativeSurface::new(),
                document: AtomicU64::new(0),
                holder: Mutex::default(),
                state: Mutex::default(),
                is_rebuilding: Arc::default(),
            };
            // A browser engine's output, like any compositor's, is premultiplied.
            s.main.set_premultiplied(true);
            s.popup.set_premultiplied(true);
            // The renderer paints a surface again for a new frame only when the surface wakes it:
            // without this a frame stayed unseen until something else drew the window.
            for surface in [&s.main, &s.popup] {
                surface.set_waker(Arc::new(|| {
                    if let Some(h) = HANDLE.get() {
                        h.app.wake()
                    }
                }));
            }
            let s = Arc::new(s);
            let weak = Arc::downgrade(&s);
            s.main.set_observer(Arc::new(move |t: rune::native_surface::FrameTiming| {
                let Some(s) = weak.upgrade() else { return };
                let mut st = s.state.lock().unwrap();
                let Some(&(_, at)) = st.arrived.iter().find(|(id, _)| *id == t.frame_id) else { return };
                let ms = |i: std::time::Instant| i.saturating_duration_since(at).as_secs_f64() * 1000.0;
                match t.completed_at {
                    None => {
                        st.arrived.retain(|(id, _)| *id >= t.frame_id);
                        push_capped(&mut st.stats.to_submit_ms, ms(t.submitted_at));
                        if let Some(d) = *DRAWING.lock().unwrap() {
                            push_capped(&mut st.stats.to_draw_ms, ms(d.began));
                            push_capped(&mut st.stats.buffer_wait_ms, d.waited.as_secs_f64() * 1000.0);
                        }
                    }
                    Some(c) => {
                        st.arrived.retain(|(id, _)| *id > t.frame_id);
                        push_capped(&mut st.stats.to_complete_ms, ms(c));
                    }
                }
            }));
            s
        })
        .clone()
}

/// Frames whose IOSurface arrived while still marked in use (by us, holding an earlier frame
/// on it): the producer reused a buffer we had not released, so zero-copy could tear.
pub static REUSED_IN_USE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Dmabufs met for the first time, each of which the renderer imports: on a producer with a steady
/// pool this stops growing once the pool has gone round (Linux).
pub static DMABUF_IMPORTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn remove(name: &str) {
    registry().lock().unwrap().remove(name);
}

static REVISION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// An overlay opened or closed: what a surface shows as the pointer depends on it.
pub(crate) fn overlays_changed() {
    REVISION.fetch_add(1, Ordering::Relaxed);
}

/// Moves whenever a surface's popup, cursor or caret changes (the view's memo keys mix it in).
pub fn revision() -> u64 {
    REVISION.load(std::sync::atomic::Ordering::Relaxed)
}

// The system's momentum after a lift. Our own scrolling has its own glide, so the window takes these events
// before any element hears them (platform.rs, `on_scroll_event`); a surface's producer has no glide of
// ours, and is given them.
thread_local! {
    // The window's hook and the elements' handlers run on the drawing thread.
    static GLIDE: RefCell<Glide> = RefCell::default();
}

#[derive(Default)]
struct Glide {
    /// The surface whose stroke lifted, and where.
    to: Option<(Weak<RuneSurface>, f32, f32, ks::Mods)>,
    /// What came before that surface heard of the lift: the fingers' events wait for the next frame, and they
    /// go to the producer first.
    waiting: Vec<(f32, f32, ks::WheelPhase)>,
}

/// More than a frame's worth of them by far; with no surface to take them they are dropped.
const WAITING: usize = 32;

/// A new stroke of the fingers: what comes of the one before is over.
pub(crate) fn fingers_began() {
    GLIDE.take();
}

/// One event of the system's momentum, in the window's points.
pub(crate) fn glided(dx: f32, dy: f32, phase: rune::GesturePhase) {
    let phase = match phase {
        rune::GesturePhase::Began => ks::WheelPhase::MomentumBegan,
        rune::GesturePhase::Ended => ks::WheelPhase::MomentumEnded,
        _ => ks::WheelPhase::Momentum,
    };
    let to = GLIDE.with_borrow_mut(|glide| {
        let to = glide.to.as_ref().and_then(|(s, x, y, mods)| Some((s.upgrade()?, *x, *y, *mods)));
        if to.is_none() && glide.waiting.len() < WAITING {
            glide.waiting.push((dx, dy, phase));
        }
        to
    });
    if let Some((surface, x, y, mods)) = to {
        surface.send(Input::Wheel { x, y, dx, dy, precise: true, phase, mods });
    }
}

impl RuneSurface {
    /// Re-runs the view it is in: its popup, cursor or caret changed, which are element properties.
    fn rebuild(&self) {
        REVISION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // One at a time.
        if HANDLE.get().is_none() || self.is_rebuilding.swap(true, Ordering::AcqRel) {
            return;
        }
        let waits = Waits(self.is_rebuilding.clone());
        self.update(move |_h: &mut Host, _tx: &mut Tx| {
            drop(waits);
            true
        });
    }

    /// `f` runs in the state that draws the element that shows it.
    fn update(&self, f: impl FnOnce(&mut Host, &mut Tx) -> bool + Send + 'static) {
        let Some(h) = HANDLE.get() else { return };
        let name = self.name.clone();
        h.update_where(move |t| t.nodes.iter().find(|(_, n)| n.props.source.as_deref() == Some(name.as_str())).map(|(id, _)| *id), f);
    }

    /// The pointer was heard of at `place`, or has left the element.
    fn points_at(self: &Arc<Self>, place: Option<Place>, tx: &mut Tx) {
        self.state.lock().unwrap().place = place;
        self.judge(tx);
    }

    /// The element lies elsewhere in the window than it did, with a pointer that has not said where it is since:
    /// until it does, the picture is not shown.
    fn lies_at(self: &Arc<Self>, rect: [f32; 4], tx: &mut Tx) {
        let had_moved = {
            let mut st = self.state.lock().unwrap();
            let had_moved = st.rect.replace(rect).is_some_and(|before| before != rect);
            if had_moved {
                st.place = None;
            }
            had_moved
        };
        if had_moved {
            self.judge(tx);
        }
    }

    /// Whether the whole of the picture's box, at the pointer, is this surface: inside the element, and at every
    /// point looked at nothing drawn over it, no edge of the window and nothing that clips it. Anything else is no.
    /// The answers come right after the handler that asked, before the next pointer event and the next frame.
    fn judge(self: &Arc<Self>, tx: &mut Tx) {
        let (pointing, place, look, keys) = {
            let mut st = self.state.lock().unwrap();
            st.look += 1;
            (st.pointing, st.place, st.look, Rc::new(st.keys.clone()))
        };
        let Some((pointing, place)) = pointing.zip(place) else { return self.found(false, look) };
        if !lies_within(pointing, place) {
            return self.found(false, look);
        }
        let points = looked_at(pointing, place.window);
        // (answers awaited, whether all so far were ours)
        let answers = Rc::new(Cell::new((points.len(), true)));
        for [x, y] in points {
            let (surface, answers, keys) = (self.clone(), answers.clone(), keys.clone());
            tx.elements_at(x, y, move |_h: &mut Host, stack, tx: &mut Tx| {
                let (left, is_ours) = answers.get();
                let topmost = stack.iter().find(|picked| !picked.key().is_some_and(|key| SEE_THROUGH.contains(&key)));
                let is_ours = is_ours && topmost.and_then(|picked| picked.key()).is_some_and(|key| keys.iter().any(|own| own == key));
                answers.set((left - 1, is_ours));
                if left == 1 {
                    surface.found(is_ours, look);
                }
                tx.live_only();
            });
        }
    }

    fn found(&self, is_inside: bool, look: u64) {
        let is_changed = {
            let mut st = self.state.lock().unwrap();
            st.look == look && std::mem::replace(&mut st.is_inside, is_inside) != is_inside && st.pointing.is_some()
        };
        if is_changed {
            self.rebuild();
        }
    }

    fn client(&self) -> Option<Arc<dyn SurfaceClient>> {
        self.state.lock().unwrap().client.clone()
    }

    /// One event of a stroke of the fingers, for a producer that says which strokes it has no use for
    /// (docs/web-view.md, "A sideways stroke"). Decided once, at its first movement, and never changed: whether
    /// the surface keeps the event, or lets it go on to what is around it.
    fn stroke(&self, w: &rune::WheelEvent, input: Input) -> bool {
        let moves = w.dx != 0.0 || w.dy != 0.0;
        let stroke = {
            let mut st = self.state.lock().unwrap();
            if w.phase == rune::GesturePhase::Began && !w.momentum {
                st.stroke = Stroke::Unmoved;
            }
            st.stroke
        };
        match stroke {
            // Its glide too.
            Stroke::Free => false,
            // Sideways is the framework's rule for a stroke's axis. One that is not waits for nothing.
            Stroke::Unmoved if moves && !w.momentum => {
                let is_free = w.dx.abs() > w.dy.abs() && self.ask(input.clone());
                self.state.lock().unwrap().stroke = if is_free { Stroke::Free } else { Stroke::Producers };
                if w.dx.abs() <= w.dy.abs() {
                    self.send(input);
                } else if is_free {
                    // The producer's stroke ends here.
                    if let Input::Wheel { x, y, precise, mods, .. } = input {
                        self.send(Input::Wheel { x, y, dx: 0.0, dy: 0.0, precise, phase: ks::WheelPhase::Ended, mods });
                    }
                }
                !is_free
            }
            // What comes before the first movement is heard by both.
            Stroke::Unmoved => {
                self.send(input);
                false
            }
            Stroke::Producers => {
                self.send(input);
                true
            }
        }
    }

    /// A stroke that this surface kept has lifted: the system's momentum after it is this surface's too.
    fn lifted(self: &Arc<Self>, x: f32, y: f32, mods: ks::Mods) {
        let waiting = GLIDE.with_borrow_mut(|glide| {
            glide.to = Some((Arc::downgrade(self), x, y, mods));
            std::mem::take(&mut glide.waiting)
        });
        for (dx, dy, phase) in waiting {
            self.send(Input::Wheel { x, y, dx, dy, precise: true, phase, mods });
        }
    }

    /// Gives the producer the first movement of a sideways stroke, and hears whether it has a use for it.
    fn ask(&self, movement: Input) -> bool {
        let (client, has_given_up) = {
            let mut st = self.state.lock().unwrap();
            (st.client.clone(), std::mem::take(&mut st.has_given_up))
        };
        let Some(c) = client else { return false };
        if has_given_up {
            c.input(NOTHING);
        }
        c.is_free_stroke(movement)
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn send(&self, input: Input) {
        self.give(input, None);
    }

    /// As [`Self::send`]; `press`: a key's press that may come back unused, by this number.
    fn give(&self, input: Input, press: Option<u64>) {
        let is_text = matches!(input, Input::Compose { .. } | Input::Commit { .. });
        let (client, has_given_up) = {
            let mut st = self.state.lock().unwrap();
            if is_text {
                st.is_composing = matches!(&input, Input::Compose { text, .. } if !text.is_empty());
            }
            (st.client.clone(), std::mem::take(&mut st.has_given_up))
        };
        let Some(c) = client else { return };
        if has_given_up && !is_text {
            c.input(NOTHING);
        }
        match press {
            Some(number) => c.press(number, input),
            None => c.input(input),
        }
    }

    /// Keeps a press that the producer is about to be given, and says its number. `None`: one that never comes
    /// back to the window.
    fn keeps(&self, name: String, mods: rune::Mods, repeat: bool) -> Option<u64> {
        // Tab walks the page's own stops, and the menu key asks for the page's menu.
        if name == "Tab" || name == "ContextMenu" {
            return None;
        }
        let mut st = self.state.lock().unwrap();
        // Where the page has a field, what types and what edits is the field's.
        if st.caret.is_some() && is_of_a_field(&name, mods) {
            return None;
        }
        st.presses += 1;
        let number = st.presses;
        if st.pressed.len() == PRESSED {
            st.pressed.pop_front();
        }
        let document = self.document.load(Ordering::Relaxed);
        st.pressed.push_back(Press { number, name, mods, repeat, at: Instant::now(), document });
        Some(number)
    }

    /// The producer had no use for this press: the window's commands get it, unless it is late or the keyboard
    /// or the page has changed since.
    fn unused(self: &Arc<Self>, number: u64) {
        let press = {
            let mut st = self.state.lock().unwrap();
            let Some(at) = st.pressed.iter().position(|p| p.number == number) else { return };
            let is_silent = st.is_silent;
            st.pressed.drain(..=at).next_back().filter(|p| !is_silent && p.at.elapsed() < ks::PAGE_ANSWER)
        };
        if let Some(press) = press {
            self.give_the_window(vec![press], false);
        }
    }

    /// A page that does not answer leaves Reload, Stop, Back and Forward to the app, also those just pressed.
    /// What it says later of any press changes nothing.
    fn silent(self: &Arc<Self>, since: u64) {
        let waiting = {
            let mut st = self.state.lock().unwrap();
            st.is_silent = true;
            std::mem::take(&mut st.pressed)
        };
        // What was pressed before the page stopped answering was dealt with, by it or by the window.
        let waiting: Vec<_> = waiting.into_iter().filter(|p| p.number >= since && p.at.elapsed() < 2 * ks::PAGE_ANSWER).collect();
        if !waiting.is_empty() {
            self.give_the_window(waiting, true);
        }
    }

    /// Tells the window of these presses as of keys that no element used. `silent_only`: of those that a page
    /// which does not answer leaves to the app.
    fn give_the_window(self: &Arc<Self>, presses: Vec<Press>, silent_only: bool) {
        let surface = self.clone();
        self.update(move |h: &mut Host, tx: &mut Tx| {
            for p in presses {
                let is_for_it = {
                    let st = surface.state.lock().unwrap();
                    st.has_keyboard && p.document == surface.document.load(Ordering::Relaxed)
                };
                if is_for_it && (!silent_only || is_listed(h, "silent", &p.name, p.mods)) {
                    let early = crate::signals::early(h, tx, 0);
                    emit(Event::Key { key: p.name, shift: p.mods.shift, cmd: p.mods.cmd, alt: p.mods.alt, ctrl: p.mods.ctrl, repeat: p.repeat, root: h.node(), early, popup: None });
                }
            }
            tx.live_only();
            false
        });
    }

    /// The composition is empty. The platform says the same just before it gives the text that is written, and a
    /// page would see a word taken back and another one typed. So it is told only when nothing comes after it.
    fn gives_up(self: &Arc<Self>) {
        if !std::mem::take(&mut self.state.lock().unwrap().is_composing) {
            return;
        }
        self.state.lock().unwrap().has_given_up = true;
        let s = self.clone();
        self.update(move |_h: &mut Host, _tx: &mut Tx| {
            if s.state.lock().unwrap().has_given_up {
                s.send(NOTHING);
            }
            false
        });
    }

    fn focused(&self, on: bool) {
        // A surface that takes edits is, as a text field, where Edit > Copy goes (field_edits.rs).
        self.update(|h: &mut Host, tx: &mut Tx| {
            h.focus_moved(tx);
            true
        });
        if !on {
            self.lift_modifiers();
            self.state.lock().unwrap().pressed.clear();
        }
        let takes_text = {
            let mut st = self.state.lock().unwrap();
            st.has_keyboard = on;
            st.caret.is_some()
        };
        self.send(Input::Focus { on });
        if takes_text {
            self.rebuild();
        }
    }

    /// Tells the producer that the modifiers it still has as down are up: their releases go elsewhere now.
    fn lift_modifiers(&self) {
        let held = std::mem::take(&mut self.state.lock().unwrap().modifiers);
        for native in held {
            self.send(Input::Key { key: ks::Key::Other, down: false, repeat: false, mods: ks::Mods::default(), native, text: None });
        }
    }

    /// A modifier key's press or release: the renderer makes no key event of one.
    fn modifier(&self, code: rune::PhysicalKeyCode, mut mods: ks::Mods, down: bool, repeat: bool) {
        use rune::PhysicalKeyCode as Code;
        // Its own flag is as the event leaves it: a page reads Shift's press with `shiftKey` set.
        match code {
            Code::ShiftLeft | Code::ShiftRight => mods.shift = down,
            Code::ControlLeft | Code::ControlRight => mods.ctrl = down,
            Code::AltLeft | Code::AltRight => mods.alt = down,
            Code::SuperLeft | Code::SuperRight => mods.meta = down,
            _ => return,
        }
        let native = scancode(Some(code));
        {
            let mut st = self.state.lock().unwrap();
            st.modifiers.retain(|held| *held != native);
            if down {
                st.modifiers.push(native);
            }
        }
        self.send(Input::Key { key: ks::Key::Other, down, repeat, mods, native, text: None });
    }

    /// Hands input to the producer as if it came from the element (tests and measurement
    /// tools: the same path as real input from this point on). Any thread.
    pub fn inject(&self, input: Input) {
        self.send(input)
    }

    /// Reports a size to the producer as if layout had given it (measurement tools, when the
    /// window is not drawing: a locked screen draws nothing, so layout does not run).
    pub fn inject_layout(&self, width: f32, height: f32, scale: f32) {
        self.laid_out(width, height, scale)
    }

    fn laid_out(&self, w: f32, h: f32, scale: f32) {
        // One that is no number is never the same as the last, and nothing can be placed in it.
        if ![w, h, scale].iter().all(|v| v.is_finite()) {
            return;
        }
        let size = SurfaceSize { width: w, height: h, scale };
        let client = {
            let mut st = self.state.lock().unwrap();
            if st.size == Some(size) {
                return;
            }
            st.size = Some(size);
            st.client.clone()
        };
        if let Some(c) = client {
            c.resized(size)
        }
    }

    /// Frame-path timings so far (measurements), and clears them.
    pub fn take_stats(&self) -> FrameStats {
        let mut st = self.state.lock().unwrap();
        let presented = st.frames;
        FrameStats { presented, ..std::mem::take(&mut st.stats) }
    }
}

impl SurfaceHost for RuneSurface {
    fn attach(self: Arc<Self>, client: Arc<dyn SurfaceClient>) -> Arc<dyn SurfaceHold> {
        static HOLDS: AtomicU64 = AtomicU64::new(1);
        let number = HOLDS.fetch_add(1, Ordering::Relaxed);
        self.pass_to(self.holder.lock().unwrap(), number, Some(client));
        Arc::new(Hold::new(self, number))
    }

    fn size(&self) -> Option<SurfaceSize> {
        self.state.lock().unwrap().size
    }

    fn leave(&self, client: &dyn SurfaceClient) {
        let holder = self.holder.lock().unwrap();
        // The client changes with the holder only.
        if self.client().is_some_and(|c| std::ptr::addr_eq(Arc::as_ptr(&c), client)) {
            self.pass_to(holder, 0, None);
        }
    }
}

impl RuneSurface {
    /// The surface changes hands, and nothing but the last picture stays.
    fn pass_to(&self, mut holder: MutexGuard<'_, u64>, number: u64, client: Option<Arc<dyn SurfaceClient>>) {
        *holder = number;
        self.document.fetch_add(1, Ordering::Relaxed);
        self.popup.clear();
        // Asked with no lock of the state's: the client may own anything.
        let is_picture_only = client.as_ref().map(|c| c.is_picture_only());
        let before = {
            let mut st = self.state.lock().unwrap();
            (st.popup, st.cursor, st.caret, st.is_composing, st.has_given_up) = Default::default();
            st.is_silent = false;
            st.pressed.clear();
            (st.pointing, st.is_inside) = Default::default();
            st.is_picture_only = is_picture_only.unwrap_or(st.is_picture_only);
            std::mem::replace(&mut st.client, client)
        };
        drop(holder);
        // With nothing held: the client may own anything.
        drop(before);
        self.rebuild();
    }
}

/// Whom a hold tells that a dmabuf could not be shown ([`SurfaceHold::when_refused`]).
type Refused = OnceLock<Box<dyn Fn() + Send + Sync>>;

/// A producer's hold on a surface, for as long as the surface says that it is this one's.
struct Hold {
    surface: Arc<RuneSurface>,
    number: u64,
    /// Used up when one of its pictures could not be shown: a producer may go on with such ones, and a line for
    /// each would be written while the window draws.
    complaint: Arc<Once>,
    /// Whom to tell that a dmabuf could not be shown ([`SurfaceHold::when_refused`]).
    refused: Arc<Refused>,
    /// The producer's buffers already known, one list a layer. They go with the hold: whoever ends it does not
    /// wait for one that the graphics card is taking in, and that one goes too.
    #[cfg(target_os = "linux")]
    imports: [Mutex<linux::Imports>; 2],
}

impl Hold {
    fn new(surface: Arc<RuneSurface>, number: u64) -> Hold {
        Hold {
            surface,
            number,
            complaint: Arc::new(Once::new()),
            refused: Arc::default(),
            #[cfg(target_os = "linux")]
            imports: Default::default(),
        }
    }

    /// Runs `f` while nobody can end this hold. `None` when it has ended.
    fn has<R>(&self, f: impl FnOnce(&RuneSurface) -> R) -> Option<R> {
        let holder = self.surface.holder.lock().unwrap();
        (*holder == self.number).then(|| f(&self.surface))
    }

    /// `f` changes what the surface shows, and says whether it did.
    fn change(&self, f: impl FnOnce(&mut State) -> bool) {
        if self.has(|s| f(&mut s.state.lock().unwrap())) == Some(true) {
            self.surface.rebuild()
        }
    }
}

impl SurfaceHold for Hold {
    fn present(&self, layer: Layer, frame: Frame<'_>, lent: Option<Lent>) {
        // One that comes too late is dropped with what it was lent with, here and below.
        if self.has(|_| ()).is_none() {
            return;
        }
        let t0 = std::time::Instant::now();
        // The graphics card may take its time with one that it does not know yet, and nobody waits for that.
        let ready = match frame.handle {
            #[cfg(target_os = "macos")]
            FrameHandle::IoSurface(ptr) => macos::ready(ptr, lent),
            FrameHandle::Bgra { data, stride } => ready_bytes(data, stride, frame.width, frame.height),
            FrameHandle::Nv12 { luma, luma_stride, chroma, chroma_stride } => {
                ready_nv12([(luma, luma_stride), (chroma, chroma_stride)], [frame.width, frame.height], frame.form)
            }
            #[cfg(target_os = "linux")]
            FrameHandle::Dmabuf { fourcc, modifier, planes } => {
                let mut imports = self.imports[(layer == Layer::Popup) as usize].lock().unwrap();
                let tells = (self.complaint.clone(), self.refused.clone());
                linux::ready(&mut imports, fourcc, modifier, planes, [frame.width, frame.height], frame.form, lent, tells)
            }
            #[allow(unreachable_patterns)]
            _ => Err("this platform cannot show that kind of frame".to_string()),
        };
        let form = frame.form;
        let Some(shown) = ready.map_or_else(|e| Some(Err(e)), |ready| self.has(|s| s.show(layer, ready, frame.alpha, form, t0))) else { return };
        if let Err(e) = shown {
            complain(&self.complaint, &e);
            #[cfg(target_os = "linux")]
            if matches!(frame.handle, FrameHandle::Dmabuf { .. }) {
                tell(&self.refused);
            }
        }
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        push_capped(&mut self.surface.state.lock().unwrap().stats.present_ms, ms);
    }

    fn popup(&self, rect: Option<[f32; 4]>) {
        self.change(|st| std::mem::replace(&mut st.popup, rect) != rect);
        if rect.is_none() {
            self.has(|s| s.popup.clear());
        }
    }

    fn cursor(&self, cursor: ks::Cursor) {
        self.change(|st| {
            let had = st.pointing.take().is_some();
            std::mem::replace(&mut st.cursor, cursor) != cursor || had
        });
    }

    fn cursor_picture(&self, picture: CursorPicture) {
        let pointing = pointing(&picture);
        let mut is_new = false;
        self.change(|st| {
            // One that the renderer does not take is the arrow.
            let before = std::mem::replace(&mut st.pointing, pointing);
            let named = std::mem::replace(&mut st.cursor, ks::Cursor::Default);
            let shape = |p: &Option<Pointing>| p.map(|p| (p.size, p.hot));
            // A box of another shape is judged anew, and is not believed until then.
            st.is_inside &= shape(&before) == shape(&pointing);
            is_new = before != pointing;
            // A named one that was shown is gone too, also where the renderer took no picture.
            is_new || named != ks::Cursor::Default
        });
        if is_new {
            let (surface, number) = (self.surface.clone(), self.number);
            self.surface.update(move |_h: &mut Host, tx: &mut Tx| {
                if *surface.holder.lock().unwrap() == number {
                    surface.judge(tx);
                }
                false
            });
        }
    }

    fn focus_next(&self, forward: bool) {
        if self.has(|_| ()).is_none() {
            return;
        }
        let (surface, number) = (self.surface.clone(), self.number);
        self.surface.update(move |h: &mut Host, tx: &mut Tx| {
            // Later, on the drawing thread: by now the surface may be another's, and the focus somewhere else. It
            // moves with nothing held, as whoever loses it is told.
            let is_ours = *surface.holder.lock().unwrap() == number;
            let has_focus = with_keyboard(h, tx).is_some_and(|s| Arc::ptr_eq(&s, &surface));
            match forward {
                _ if !is_ours || !has_focus => {}
                true => tx.focus_next_in("kit-root", true),
                false => tx.focus_previous_in("kit-root", true),
            }
            false
        });
    }

    fn caret(&self, caret: Option<Caret>) {
        self.change(|st| std::mem::replace(&mut st.caret, caret) != caret);
    }

    fn when_refused(&self, tell: Box<dyn Fn() + Send + Sync>) {
        let _ = self.refused.set(tell);
    }

    fn clear(&self) {
        self.has(|s| s.main.clear());
    }

    fn moved_on(&self) {
        self.has(|s| s.document.fetch_add(1, Ordering::Relaxed));
    }

    fn unused(&self, press: u64) {
        if self.has(|_| ()).is_some() {
            self.surface.unused(press);
        }
    }

    fn silent(&self, since: u64) {
        if self.has(|_| ()).is_some() {
            self.surface.silent(since);
        }
    }

    fn answers(&self) {
        self.has(|s| s.state.lock().unwrap().is_silent = false);
    }

    fn copy(&self, text: String, then: Box<dyn FnOnce(bool) + Send>) {
        if self.has(|_| ()).is_none() {
            return;
        }
        let (surface, number) = (self.surface.clone(), self.number);
        self.surface.update(move |_h: &mut Host, tx: &mut Tx| {
            // By now the surface may show another page.
            if *surface.holder.lock().unwrap() == number {
                tx.copy_then(text, |_: &mut Host, result, _| {
                    // (Nothing of what was to be copied is said.)
                    if let Err(e) = &result {
                        eprintln!("kit: what was copied in a web page was not put on the clipboard: {e}");
                    }
                    then(result.is_ok());
                });
            }
            false
        });
    }

    fn stop(&self) {
        let holder = self.surface.holder.lock().unwrap();
        if *holder == self.number {
            // The client changes with the holder only.
            let client = self.surface.client();
            self.surface.pass_to(holder, 0, client);
        }
    }

    fn end(&self) {
        let holder = self.surface.holder.lock().unwrap();
        if *holder == self.number {
            self.surface.pass_to(holder, 0, None);
        }
    }
}

/// A frame that the renderer can take at once.
enum Ready {
    Bytes(ByteFrame),
    #[cfg(target_os = "macos")]
    Buffer(rune::native_surface::macos::PixelBuffer),
    #[cfg(target_os = "linux")]
    Card(rune::native_surface::linux::Dmabuf),
}

impl RuneSurface {
    /// The person asked for this, by a key or from a menu.
    pub(crate) fn edit(&self, edit: ks::Edit) {
        if let Some(client) = self.client() {
            client.edit(edit);
        }
    }

    /// The person pressed Paste, or chose it. The clipboard is read now and for no other reason, off this thread,
    /// and goes to whoever had the surface at the press.
    pub(crate) fn paste(self: &Arc<Self>, tx: &mut Tx) {
        let (s, number) = (self.clone(), *self.holder.lock().unwrap());
        tx.read_clipboard(move |_h: &mut Host, content, _tx| {
            if !content.has_plain() || *s.holder.lock().unwrap() != number {
                return;
            }
            if let Some(client) = s.client() {
                client.paste(content.text());
            }
        });
    }

    fn show(&self, layer: Layer, ready: Ready, alpha: Alpha, form: Form, arrived: std::time::Instant) -> Result<(), String> {
        let target = if layer == Layer::Main { &self.main } else { &self.popup };
        target.set_premultiplied(alpha == Alpha::Premultiplied);
        let id = {
            let mut st = self.state.lock().unwrap();
            st.frames += 1;
            let id = st.frames;
            if layer == Layer::Main {
                st.arrived.push_back((id, arrived));
                if st.arrived.len() > 64 {
                    st.arrived.pop_front();
                }
            }
            id
        };
        // A picture that is turned, or whose pixels are not square, says so to the renderer, which draws it
        // turned and fits it by the size it is seen at: no pixel is moved for it.
        let is_plain = form.turn == ks::Turn::default() && form.pixel.wide == form.pixel.high;
        match ready {
            Ready::Bytes(frame) if is_plain => target.push_bytes(frame, id),
            Ready::Bytes(frame) => push_formed(target, VideoFrame::builder_from_bytes(frame, id), form),
            #[cfg(target_os = "macos")]
            Ready::Buffer(frame) => target.push(frame, id),
            #[cfg(target_os = "linux")]
            Ready::Card(frame) if is_plain => target.push_dmabuf(frame, id),
            #[cfg(target_os = "linux")]
            Ready::Card(frame) => push_formed(target, VideoFrame::builder_from_gpu(rune::native_surface::GpuFrame::from_dmabuf(frame), id), form),
        }
    }
}

fn push_formed(target: &NativeSurface, frame: Result<rune::VideoFrameBuilder, rune::FrameError>, form: Form) -> Result<(), String> {
    let pixel = SampleAspect::new(form.pixel.wide, form.pixel.high).map_err(|e| e.to_string())?;
    let frame = frame.and_then(|f| f.sample_aspect(pixel).orient(orient(form.turn))).map_err(|e| e.to_string())?;
    target.push_video_frame(&frame.build());
    Ok(())
}

/// The renderer's word for a turn.
fn orient(turn: ks::Turn) -> Orient {
    match (turn.quarters % 4, turn.is_mirrored) {
        (0, false) => Orient::UP,
        (1, false) => Orient::ROTATE_90_CW,
        (2, false) => Orient::ROTATE_180,
        (_, false) => Orient::ROTATE_270_CW,
        (0, true) => Orient::FLIP_H,
        (1, true) => Orient::TRANSVERSE,
        (2, true) => Orient::FLIP_V,
        (_, true) => Orient::TRANSPOSE,
    }
}

/// The renderer's words for a YCbCr picture's colours. Its transfer stays sRGB ([`ks::YuvColor::transfer`]).
fn color_info(color: ks::YuvColor) -> ColorInfo {
    let matrix = match color.matrix {
        ks::Matrix::Bt601 => Matrix::Bt601,
        ks::Matrix::Bt709 => Matrix::Bt709,
        ks::Matrix::Bt2020 => Matrix::Bt2020,
    };
    ColorInfo { matrix, ..ColorInfo::default() }
}

/// The two planes without the space after their rows.
fn ready_nv12(planes: [(&[u8], u32); 2], [w, h]: [u32; 2], form: Form) -> Result<Ready, String> {
    let row = w as usize;
    let packed = |(data, stride): (&[u8], u32), rows: usize| -> Result<Vec<u8>, String> {
        let mut packed = Vec::with_capacity(row * rows);
        for y in 0..rows {
            let start = y * stride as usize;
            packed.extend_from_slice(data.get(start..start + row).ok_or("frame shorter than its size")?);
        }
        Ok(packed)
    };
    let planes = [packed(planes[0], h as usize)?, packed(planes[1], h as usize / 2)?];
    let format = if form.color.is_full_range { Format::Nv12Full } else { Format::Nv12Video };
    Ok(Ready::Bytes(ByteFrame { width: w, height: h, format, color: color_info(form.color), planes }))
}

/// A dmabuf that could not be shown: its producer may go another way.
#[cfg(target_os = "linux")]
fn tell(refused: &Refused) {
    if let Some(tell) = refused.get() {
        tell()
    }
}

/// Says once for each hold that a picture of it is not shown.
fn complain(once: &Once, why: &str) {
    once.call_once(|| eprintln!("kit: surface frame: {why}"));
}

/// Dropped when a rebuild runs, and also when its window went away before it could.
struct Waits(Arc<AtomicBool>);

impl Drop for Waits {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn push_capped(v: &mut Vec<f64>, x: f64) {
    if v.len() >= 4096 {
        v.remove(0);
    }
    v.push(x)
}

fn ready_bytes(data: &[u8], stride: u32, w: u32, h: u32) -> Result<Ready, String> {
    let row = w as usize * 4;
    let mut packed = Vec::with_capacity(row * h as usize);
    for y in 0..h as usize {
        let start = y * stride as usize;
        packed.extend_from_slice(data.get(start..start + row).ok_or("frame shorter than its size")?);
    }
    Ok(Ready::Bytes(ByteFrame { width: w, height: h, format: Format::Bgra, color: ColorInfo::default(), planes: [packed, Vec::new()] }))
}

#[cfg(target_os = "macos")]
mod macos {
    use super::*;
    use rune::native_surface::macos::{IOSurfaceRef, PixelBuffer};
    use std::ffi::c_void;

    #[link(name = "IOSurface", kind = "framework")]
    unsafe extern "C" {
        fn IOSurfaceIncrementUseCount(s: *mut c_void);
        fn IOSurfaceIsInUse(s: *mut c_void) -> bool;
        fn IOSurfaceDecrementUseCount(s: *mut c_void);
        fn CFRetain(p: *const c_void) -> *const c_void;
        fn CFRelease(p: *const c_void);
    }

    struct Held(*mut c_void);
    // SAFETY: an IOSurfaceRef may be retained, released and have its use count changed from any
    // thread.
    unsafe impl Send for Held {}
    impl Drop for Held {
        fn drop(&mut self) {
            // SAFETY: retained and counted in `push`.
            unsafe {
                IOSurfaceDecrementUseCount(self.0);
                CFRelease(self.0);
            }
        }
    }

    pub(super) fn copy_mode() -> bool {
        static C: OnceLock<bool> = OnceLock::new();
        *C.get_or_init(|| std::env::var("KIT_SURFACE_COPY").is_ok_and(|v| v == "1"))
    }

    pub(super) fn ready(ptr: *mut c_void, lent: Option<Lent>) -> Result<Ready, String> {
        if ptr.is_null() {
            return Err("null IOSurface".into());
        }
        if copy_mode() {
            return copy::ready(ptr);
        }
        // A buffer we still hold an earlier frame on: the producer did not wait for us (Chromium's
        // pool does not always honour the use count). Its new content is complete, so this frame
        // is copied, and the surface is not held again.
        // SAFETY: a live IOSurfaceRef lent for this call.
        if unsafe { IOSurfaceIsInUse(ptr) } {
            super::REUSED_IN_USE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return copy::ready(ptr);
        }
        // SAFETY: the producer lends a live IOSurfaceRef for this call; we retain it and mark
        // it in use before returning, and undo both once the renderer has released the frame.
        let held = unsafe {
            CFRetain(ptr);
            IOSurfaceIncrementUseCount(ptr);
            Held(ptr)
        };
        // SAFETY: as above; `held` keeps it alive and in use.
        let surface = unsafe { &*ptr.cast::<IOSurfaceRef>() };
        let pb = PixelBuffer::from_io_surface(surface, ColorInfo::default())?.on_release(move || drop((held, lent)));
        Ok(Ready::Buffer(pb))
    }

    /// The copying path: one blit per frame into a small pool of IOSurfaces the renderer owns.
    mod copy {
        use super::*;
        use objc2::rc::Retained;
        use objc2::runtime::ProtocolObject;
        use objc2_metal::*;
        use std::sync::atomic::{AtomicBool, Ordering};

        unsafe extern "C" {
            fn IOSurfaceGetWidth(s: *mut c_void) -> usize;
            fn IOSurfaceGetHeight(s: *mut c_void) -> usize;
            fn IOSurfaceCreate(props: *const c_void) -> *mut c_void;
        }
        #[link(name = "CoreFoundation", kind = "framework")]
        unsafe extern "C" {}

        struct Slot {
            surface: *mut c_void,
            w: usize,
            h: usize,
            busy: Arc<AtomicBool>,
        }
        // SAFETY: IOSurfaceRefs are thread-safe to retain and use; slots are behind a mutex.
        unsafe impl Send for Slot {}

        struct Copier {
            device: Retained<ProtocolObject<dyn MTLDevice>>,
            queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
            slots: Vec<Slot>,
        }
        // SAFETY: Metal devices and queues are thread-safe.
        unsafe impl Send for Copier {}

        fn copier() -> &'static Mutex<Option<Copier>> {
            static C: OnceLock<Mutex<Option<Copier>>> = OnceLock::new();
            C.get_or_init(|| {
                let device = MTLCreateSystemDefaultDevice();
                Mutex::new(device.and_then(|d| d.newCommandQueue().map(|q| Copier { device: d, queue: q, slots: Vec::new() })))
            })
        }

        fn new_surface(w: usize, h: usize) -> *mut c_void {
            use objc2_core_foundation::{CFDictionary, CFNumber, CFString, CFType};
            let k = |s: &str| CFString::from_str(s);
            let n = |v: i64| CFNumber::new_i64(v);
            let keys = [k("IOSurfaceWidth"), k("IOSurfaceHeight"), k("IOSurfaceBytesPerElement"), k("IOSurfacePixelFormat")];
            let vals = [n(w as i64), n(h as i64), n(4), n(0x42475241 /* 'BGRA' */)];
            let kr: Vec<&CFType> = keys.iter().map(|x| x.as_ref()).collect();
            let vr: Vec<&CFType> = vals.iter().map(|x| x.as_ref()).collect();
            let dict = CFDictionary::from_slices(&kr, &vr);
            // SAFETY: a valid properties dictionary.
            unsafe { IOSurfaceCreate((&*dict as *const CFDictionary<CFType, CFType>).cast()) }
        }

        fn texture(dev: &ProtocolObject<dyn MTLDevice>, s: *mut c_void, w: usize, h: usize) -> Option<Retained<ProtocolObject<dyn MTLTexture>>> {
            let d = MTLTextureDescriptor::new();
            d.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
            // SAFETY: plain sizes.
            unsafe {
                d.setWidth(w);
                d.setHeight(h);
            }
            d.setUsage(MTLTextureUsage::ShaderRead);
            d.setStorageMode(MTLStorageMode::Shared);
            // SAFETY: `s` is a live BGRA IOSurface of this size.
            unsafe { dev.newTextureWithDescriptor_iosurface_plane(&d, &*s.cast(), 0) }
        }

        pub(super) fn ready(src: *mut c_void) -> Result<Ready, String> {
            let mut g = copier().lock().unwrap();
            let c = g.as_mut().ok_or("no Metal device")?;
            // SAFETY: `src` is live for this call.
            let (w, h) = unsafe { (IOSurfaceGetWidth(src), IOSurfaceGetHeight(src)) };
            c.slots.retain(|s| s.busy.load(Ordering::Acquire) || (s.w == w && s.h == h));
            let i = match c.slots.iter().position(|s| !s.busy.load(Ordering::Acquire)) {
                Some(i) => i,
                None => {
                    let surface = new_surface(w, h);
                    if surface.is_null() {
                        return Err("IOSurfaceCreate failed".into());
                    }
                    c.slots.push(Slot { surface, w, h, busy: Arc::new(AtomicBool::new(false)) });
                    c.slots.len() - 1
                }
            };
            let dst = c.slots[i].surface;
            let from = texture(&c.device, src, w, h).ok_or("cannot wrap the frame")?;
            let to = texture(&c.device, dst, w, h).ok_or("cannot wrap the pool buffer")?;
            let cb = c.queue.commandBuffer().ok_or("no command buffer")?;
            let blit = cb.blitCommandEncoder().ok_or("no blit encoder")?;
            // SAFETY: both textures are w by h.
            unsafe { blit.copyFromTexture_toTexture(&from, &to) };
            blit.endEncoding();
            cb.commit();
            // The source goes back to the producer when we return: wait for the copy.
            cb.waitUntilCompleted();
            let busy = c.slots[i].busy.clone();
            busy.store(true, Ordering::Release);
            drop(g);
            // SAFETY: `dst` is our own surface, not written again until `busy` clears.
            let surface = unsafe { &*dst.cast::<IOSurfaceRef>() };
            let pb = PixelBuffer::from_io_surface(surface, ColorInfo::default())?.on_release(move || busy.store(false, Ordering::Release));
            Ok(Ready::Buffer(pb))
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use rune::native_surface::linux::{DRM_FORMAT_NV12, DRM_FORMAT_P010, Dmabuf, DmabufBuffer, DmabufPlane};
    use std::fs::File;
    use std::os::fd::{BorrowedFd, OwnedFd};
    use std::os::unix::fs::MetadataExt;

    /// How many of a producer's buffers we know again for one layer. It has to be at least the
    /// producer's pool: with fewer, a pool taken in turn is never found. Chromium's capturer has
    /// 11 (`kDesignLimitMaxFrames` and one, `frame_sink_video_capturer_impl.h`).
    const KEPT: usize = 16;

    /// What tells one buffer from another: the file behind each plane (the descriptors are new at
    /// every frame, the files are not) and its layout.
    #[derive(PartialEq, Eq)]
    struct Key {
        planes: Vec<(u64, u64, u32, u32)>,
        size: [u32; 2],
        fourcc: u32,
        modifier: u64,
    }

    #[derive(Default)]
    pub(super) struct Imports(Vec<(Key, Arc<DmabufBuffer>)>);

    impl Imports {
        /// The renderer's buffer for these planes: the one made before for the same files, so
        /// that it is imported on the graphics card once and not at every frame.
        fn buffer(&mut self, fourcc: u32, modifier: u64, planes: &[ks::DmabufPlane], size: [u32; 2]) -> Result<Arc<DmabufBuffer>, String> {
            let mut fds = Vec::with_capacity(planes.len());
            let mut key = Key { planes: Vec::with_capacity(planes.len()), size, fourcc, modifier };
            for p in planes {
                // SAFETY: the producer's descriptor, open for the whole call it lends it in.
                let lent = unsafe { BorrowedFd::borrow_raw(p.fd) };
                let file = File::from(lent.try_clone_to_owned().map_err(|e| format!("dmabuf descriptor: {e}"))?);
                let m = file.metadata().map_err(|e| format!("dmabuf descriptor: {e}"))?;
                key.planes.push((m.dev(), m.ino(), p.offset, p.stride));
                fds.push(OwnedFd::from(file));
            }
            // Another size is another pool: the old one's buffers are the producer's to free.
            self.0.retain(|(k, _)| k.size == size);
            if let Some(i) = self.0.iter().position(|(k, _)| *k == key) {
                let hit = self.0.remove(i);
                let buffer = hit.1.clone();
                self.0.push(hit);
                return Ok(buffer);
            }
            let planes = fds.into_iter().zip(planes).map(|(fd, p)| DmabufPlane { fd, offset: p.offset, stride: p.stride, modifier }).collect();
            let buffer = Arc::new(DmabufBuffer::from_planes(planes, size, fourcc)?);
            DMABUF_IMPORTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if self.0.len() == KEPT {
                self.0.remove(0);
            }
            self.0.push((key, buffer.clone()));
            Ok(buffer)
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn ready(
        imports: &mut Imports,
        fourcc: u32,
        modifier: u64,
        planes: &[ks::DmabufPlane],
        size: [u32; 2],
        form: Form,
        lent: Option<Lent>,
        (complaint, refused): (Arc<Once>, Arc<Refused>),
    ) -> Result<Ready, String> {
        let buffer = imports.buffer(fourcc, modifier, planes, size)?;
        // No fence: the engine hands a frame over once its own drawing into it has finished.
        // The renderer calls this when it has read the frame, and drops it uncalled for a frame that it
        // never drew: `lent` goes with it either way.
        let dmabuf = Dmabuf::new(buffer);
        // Said of a YCbCr picture only (NV12, P010): an RGB one keeps what the renderer takes it for.
        let is_yuv = matches!(fourcc, DRM_FORMAT_NV12 | DRM_FORMAT_P010);
        let dmabuf = if is_yuv { dmabuf.with_color(color_info(form.color)).with_full_range(form.color.is_full_range) } else { dmabuf };
        let frame = dmabuf.on_read(move |read| {
            drop(lent);
            if let Err(e) = read {
                complain(&complaint, &format!("not read: {e}"));
                tell(&refused);
            }
        });
        // Said once: what the pack and a first trial on a card need to know.
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| eprintln!("kit: surface dmabuf {fourcc:#010x} modifier {modifier:#018x}, {} plane(s), {}x{}", planes.len(), size[0], size[1]));
        Ok(Ready::Card(frame))
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::os::fd::{AsRawFd, FromRawFd};
        use std::sync::mpsc::{Receiver, TryRecvError, channel};

        fn memory(bytes: u64) -> File {
            named(c"frame", bytes)
        }

        fn named(name: &std::ffi::CStr, bytes: u64) -> File {
            // SAFETY: a new anonymous file.
            let fd = unsafe { libc::memfd_create(name.as_ptr(), libc::MFD_CLOEXEC) };
            assert!(fd >= 0);
            // SAFETY: just made, ours.
            let f = unsafe { File::from_raw_fd(fd) };
            f.set_len(bytes).unwrap();
            f
        }

        /// Presents one of 64 by 64, and gives back where its return is seen.
        fn show(hold: &Arc<dyn SurfaceHold>, f: &File, layer: Layer, stride: u32) -> Receiver<()> {
            let (lent, back) = channel::<()>();
            let planes = [ks::DmabufPlane { fd: f.as_raw_fd(), offset: 0, stride }];
            let handle = FrameHandle::Dmabuf { fourcc: 0x3432_5241, modifier: 0, planes: &planes };
            hold.present(layer, Frame { handle, width: 64, height: 64, alpha: Alpha::Premultiplied, form: Default::default() }, Some(Box::new(lent)));
            back
        }

        /// Nobody sends: the channel is closed when the frame's end of it is dropped.
        fn is_back(back: &Receiver<()>) -> bool {
            back.try_recv() == Err(TryRecvError::Disconnected)
        }

        #[test]
        fn a_buffer_is_known_again_by_its_file() {
            let (a, b) = (memory(64 * 64 * 4), memory(64 * 64 * 4));
            let mut imports = Imports::default();
            let mut get = |f: &File, size: [u32; 2]| {
                let lent = f.try_clone().unwrap();
                let plane = [ks::DmabufPlane { fd: lent.as_raw_fd(), offset: 0, stride: 64 * 4 }];
                // DRM_FORMAT_ARGB8888, linear.
                imports.buffer(0x3432_5241, 0, &plane, size).unwrap()
            };
            let first = get(&a, [64, 64]);
            assert!(Arc::ptr_eq(&first, &get(&a, [64, 64])), "the same file under a new descriptor");
            assert!(!Arc::ptr_eq(&first, &get(&b, [64, 64])), "another file");
            // Chromium's pool, taken in turn: the second round makes nothing new.
            let pool: Vec<File> = (0..11).map(|_| memory(64 * 64 * 4)).collect();
            let round: Vec<_> = pool.iter().map(|f| get(f, [64, 64])).collect();
            for (f, before) in pool.iter().zip(&round) {
                assert!(Arc::ptr_eq(before, &get(f, [64, 64])), "a buffer of the pool, a round later");
            }
            get(&a, [64, 32]);
            assert_eq!(imports.0.len(), 1, "another size drops the buffers of the old one");
        }

        /// Without a window nothing is drawn, so these are the frames that the renderer never reads;
        /// one that it did read is seen by the web view's own checks (tests/tools/web-probe).
        #[test]
        fn a_frame_is_lent_until_nothing_reads_it() {
            let s = super::super::get("lent").attach(Arc::new(super::super::tests::Nobody));
            let (file, other) = (memory(64 * 64 * 4), memory(64 * 64 * 4));
            let first = show(&s, &file, Layer::Main, 64 * 4);
            let popup = show(&s, &file, Layer::Popup, 64 * 4);
            assert!(!is_back(&first), "the newest frame is still ours");
            let second = show(&s, &other, Layer::Main, 64 * 4);
            assert!(is_back(&first) && !is_back(&second), "a newer one took its place");
            assert!(!is_back(&popup), "but not that of the other layer");
            s.popup(None);
            assert!(is_back(&popup), "hidden");
            let (refused, refusals) = channel::<()>();
            s.when_refused(Box::new(move || _ = refused.send(())));
            assert!(is_back(&show(&s, &file, Layer::Main, 1)), "one that cannot be shown is back at once");
            assert_eq!(refusals.try_iter().count(), 1, "and its producer hears that it was a dmabuf");
            assert!(!is_back(&second), "and changes nothing");
            let (lent, back) = channel::<()>();
            let handle = FrameHandle::Bgra { data: &[0; 4], stride: 4 };
            s.present(Layer::Main, Frame { handle, width: 1, height: 1, alpha: Alpha::Premultiplied, form: Default::default() }, Some(Box::new(lent)));
            assert!(is_back(&back) && is_back(&second), "memory is copied within the call");
        }

        /// The graphics card has the memory of a producer's buffers for as long as they are kept.
        #[test]
        fn a_hold_that_is_gone_keeps_no_buffer() {
            let surface = super::super::get("stopped-with-buffers");
            let hold = surface.clone().attach(Arc::new(super::super::tests::Nobody));
            let files: Vec<File> = (0..4).map(|_| named(c"kept-buffer", 64 * 64 * 4)).collect();
            // Those that this check itself has are none of the surface's.
            let kept = || {
                let names = std::fs::read_dir("/proc/self/fd").unwrap().filter_map(|f| std::fs::read_link(f.ok()?.path()).ok());
                names.filter(|name| name.to_string_lossy().contains("kept-buffer")).count() - files.len()
            };
            let popup = show(&hold, &files[0], Layer::Popup, 64 * 4);
            let main: Vec<_> = files[..3].iter().map(|f| show(&hold, f, Layer::Main, 64 * 4)).collect();
            assert_eq!(kept(), 4, "each layer's own");
            assert_eq!(surface.take_stats().present_ms.len(), 4);
            hold.stop();
            assert!(is_back(&popup) && !is_back(&main[2]), "the last picture stays");
            assert!(is_back(&show(&hold, &files[3], Layer::Main, 64 * 4)) && !is_back(&main[2]), "one that comes too late");
            assert_eq!((kept(), surface.take_stats().present_ms.len()), (4, 0), "it is not kept, and in no measurement");
            drop(hold);
            assert_eq!(kept(), 1, "that of the last picture");
            surface.attach(Arc::new(super::super::tests::Nobody)).clear();
            assert!(is_back(&main[2]) && kept() == 0, "taken away");
        }
    }
}

pub(crate) fn cursor(c: ks::Cursor) -> rune::Cursor {
    use ks::Cursor as C;
    use rune::Cursor as R;
    match c {
        C::Default => R::Default,
        C::ContextMenu => R::ContextMenu,
        C::VerticalText => R::VerticalText,
        C::Pointer => R::Pointer,
        C::Text => R::Text,
        C::Wait => R::Wait,
        C::Progress => R::Progress,
        C::Help => R::Help,
        C::Crosshair => R::Crosshair,
        C::Move => R::Move,
        C::Grab => R::Grab,
        C::Grabbing => R::Grabbing,
        C::NotAllowed => R::NotAllowed,
        C::ColResize => R::ResizeColumn,
        C::RowResize => R::ResizeRow,
        C::EwResize => R::ResizeEw,
        C::NsResize => R::ResizeNs,
        C::NeswResize => R::ResizeNesw,
        C::NwseResize => R::ResizeNwse,
        C::ZoomIn => R::ZoomIn,
        C::ZoomOut => R::ZoomOut,
        C::Copy => R::Copy,
        C::Alias => R::Alias,
        C::Cell => R::Cell,
        C::None => R::Hidden,
    }
}

/// The renderer's cursor of a producer's picture: its pixels with the colour no longer multiplied by alpha.
fn pointing(picture: &CursorPicture) -> Option<Pointing> {
    let (width, height, scale, hot) = (picture.width(), picture.height(), picture.scale(), picture.hot());
    let image = CursorImage::rgba(width, height, &straight_rgba(picture.bgra()), hot, scale)?;
    Some(Pointing { image, size: [width as f32 / scale, height as f32 / scale], hot: hot.map(|at| at as f32 / scale) })
}

fn straight_rgba(bgra: &[u8]) -> Vec<u8> {
    bgra.as_chunks::<4>().0.iter()
        .flat_map(|p| {
            let a = u32::from(p[3]);
            let straight = |c: u8| (u32::from(c) * 255 + a / 2).checked_div(a).unwrap_or(0).min(255) as u8;
            [straight(p[2]), straight(p[1]), straight(p[0]), p[3]]
        })
        .collect()
}

/// Whether the box is inside the element by the element's own numbers.
fn lies_within(pointing: Pointing, place: Place) -> bool {
    (0..2).all(|i| place.at[i] - pointing.hot[i] >= 0.0 && place.at[i] - pointing.hot[i] + pointing.size[i] <= place.size[i])
}

/// The points of the window to look at for a box at this pointer: its corners, and between them no farther apart
/// than [`APART`]. Each is just inside.
fn looked_at(pointing: Pointing, pointer: [f32; 2]) -> Vec<[f32; 2]> {
    let along = |i: usize| {
        let (from, long) = (pointer[i] - pointing.hot[i] + 0.25, (pointing.size[i] - 0.5).max(0.0));
        let steps = (long / APART).ceil().max(1.0) as u32;
        (0..=steps).map(move |n| from + long * n as f32 / steps as f32)
    };
    along(1).flat_map(|y| along(0).map(move |x| [x, y])).collect()
}

pub(crate) fn mods(m: rune::Mods) -> ks::Mods {
    ks::Mods { shift: m.shift, ctrl: m.ctrl, alt: m.alt, meta: m.logo || (cfg!(target_os = "macos") && m.cmd) }
}

fn key(k: &rune::KeyEvent) -> Option<(ks::Key, Option<String>)> {
    use ks::Key as K;
    use rune::Key as R;
    Some(match &k.key {
        R::Text(t) if t == " " => (K::Space, Some(" ".into())),
        R::Text(t) => (K::Text(t.clone()), Some(t.clone())),
        R::Command(c) => (K::Text(c.to_string()), None),
        R::Enter => (K::Enter, Some("\r".into())),
        R::Tab => (K::Tab, None),
        R::Backspace => (K::Backspace, None),
        R::Delete => (K::Delete, None),
        R::Escape => (K::Escape, None),
        R::Left => (K::Left, None),
        R::Right => (K::Right, None),
        R::Up => (K::Up, None),
        R::Down => (K::Down, None),
        R::Home => (K::Home, None),
        R::End => (K::End, None),
        R::PageUp => (K::PageUp, None),
        R::PageDown => (K::PageDown, None),
        R::Function(n) => (K::F(*n), None),
        R::Modifier { .. } => return None,
        _ => (K::Other, None),
    })
}

/// The platform's own code for a physical key (the kernel's on Linux, the virtual key code on macOS), 0 if unknown.
fn scancode(code: Option<rune::PhysicalKeyCode>) -> u32 {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use rune_window::keyboard::PhysicalKeyExtScancode;
        code.and_then(|c| c.to_scancode()).unwrap_or(0)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = code;
        0
    }
}

/// A key that is down, to know its release and repeats again: by its place, and by its name where that is not known.
/// (The name alone would not do: with Control let go first, a letter's release may carry another one.)
struct Pressed {
    code: Option<rune::PhysicalKeyCode>,
    key: ks::Key,
}

impl Pressed {
    fn is(&self, code: Option<rune::PhysicalKeyCode>, key: &ks::Key) -> bool {
        match self.code {
            Some(_) => self.code == code,
            None => self.key == *key,
        }
    }
}

/// The most presses that may still come back.
const PRESSED: usize = 64;

/// A key's press that its producer may yet say it had no use for.
struct Press {
    number: u64,
    /// As the `key` event names it.
    name: String,
    mods: rune::Mods,
    repeat: bool,
    at: Instant,
    /// The one that the surface showed then.
    document: u64,
}

/// Whether the window's published commands name this press in `list` (docs/commands.md, "Keys and focus").
fn is_listed(h: &Host, list: &str, name: &str, mods: rune::Mods) -> bool {
    let commands = h.tree().commands_kept(h.root);
    commands.is_some_and(|doc| kit_core::props::is_listed_stroke(&doc, list, name, mods.cmd, mods.ctrl, mods.alt, mods.shift))
}

/// Whether a key in a page's field is the field's whatever it says of it: typing and moving, and the editing
/// chords. One of these that does nothing there (an Undo with nothing to undo) is not the app's.
fn is_of_a_field(name: &str, mods: rune::Mods) -> bool {
    if !(mods.cmd || mods.ctrl || mods.alt) {
        return true;
    }
    if !(mods.cmd || mods.ctrl) {
        return false;
    }
    matches!(name, "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Home" | "End" | "Backspace" | "Delete")
        || matches!(name.to_lowercase().as_str(), "a" | "c" | "v" | "x" | "y" | "z")
}

/// The Copy, Cut or Paste that a key is, as the renderer's own fields take it. `None`: any other.
enum Chord {
    Edit(ks::Edit),
    Paste,
}

fn chord(k: &rune::KeyEvent) -> Option<Chord> {
    // Where Command is the logo key of this system, a page's own engine knows nothing of it.
    let is_logo_command = rune::mac_keys() && !cfg!(target_os = "macos");
    match k.edit_command() {
        Some('c') => Some(Chord::Edit(ks::Edit::Copy)),
        Some('x') => Some(Chord::Edit(ks::Edit::Cut)),
        Some('v') => Some(Chord::Paste),
        Some('a') if is_logo_command => Some(Chord::Edit(ks::Edit::SelectAll)),
        Some('z') if is_logo_command => Some(Chord::Edit(if k.mods.shift { ks::Edit::Redo } else { ks::Edit::Undo })),
        // A page would cut by itself, to a clipboard that nobody else reads, and the text would be gone.
        None if !rune::mac_keys() && k.key == rune::Key::Delete && k.mods == rune::Mods::SHIFT => Some(Chord::Edit(ks::Edit::Cut)),
        _ => None,
    }
}

/// The surface of the node `id`, when whoever draws on it takes the person's edits.
pub(crate) fn takes_edits(tree: &kit_core::tree::Tree, id: kit_core::NodeId) -> Option<Arc<RuneSurface>> {
    let node = tree.nodes.get(&id).filter(|n| n.kind == Kind::Surface)?;
    let s = get(node.props.source.as_deref().unwrap_or(""));
    s.client().is_some_and(|c| c.takes_edits()).then_some(s)
}

/// The surface of the element that has the window's keyboard.
fn with_keyboard(h: &Host, tx: &Tx) -> Option<Arc<RuneSurface>> {
    let tree = h.tree();
    let node = &tree.nodes[&tree.find_key_in(h.root, tx.focused()?)?];
    (node.kind == Kind::Surface).then(|| get(node.props.source.as_deref().unwrap_or("")))
}

/// What an input method makes, for a surface that takes text (`element` draws its caret). The renderer gives it to
/// its own text field when that has the keyboard, and here otherwise.
pub(crate) fn composed(h: &mut Host, ime: &Ime, tx: &mut Tx) -> bool {
    // The one that the text is in: the keyboard may be elsewhere by the time it ends.
    let has_it = |st: &State| st.is_composing || st.has_given_up && matches!(ime, Ime::Commit(_));
    let composing = registry().lock().unwrap().values().find(|s| has_it(&s.state.lock().unwrap())).cloned();
    let Some(s) = composing.or_else(|| with_keyboard(h, tx)) else { return false };
    match ime {
        Ime::Preedit(text, ..) if text.is_empty() => s.gives_up(),
        Ime::Preedit(text, cursor, clauses) => {
            let characters = |bytes: usize| text.get(..bytes).map_or_else(|| text.chars().count(), |before| before.chars().count());
            let parts = clauses.iter().map(|c| Part { from: characters(c.range().start), to: characters(c.range().end), is_chosen: c.is_target() }).collect();
            s.send(Input::Compose { text: text.clone(), cursor: characters(cursor.map_or(text.len(), |c| c.1)), parts });
        }
        Ime::Commit(text) => s.send(Input::Commit { text: text.clone() }),
        // Text that is written already is not taken back to be composed again (docs/web-view.md).
        Ime::Select(_) | Ime::Enabled | Ime::Disabled => return false,
    }
    tx.live_only();
    true
}

/// The element for a `surface` node: the main picture, the popup above it, and input to the
/// producer. Called from the view, with the node's key and its border's widths (top, right, bottom,
/// left); `e`'s styles are applied by the caller.
pub fn element(id: NodeId, node_key: &str, source: &str, [top, right, bottom, left]: [f32; 4], is_covered: bool) -> El {
    let s = get(source);
    let mut st = s.state.lock().unwrap();
    if st.is_picture_only {
        // The renderer scales it into the box (`object-fit: contain`): its own pictures are not made for one.
        return el().native_surface(&s.main, SurfaceFit::Fit);
    }
    let (popup, size) = (st.popup, st.size.unwrap_or_default());
    let keys = [format!("{node_key}-box-{id}-{source}"), format!("{node_key}-caret-{id}-{source}")];
    st.keys = keys.clone();
    // With something of ours open over the page, its picture is the arrow, and stays it once that is closed
    // until the pointer says again where it is: what is closing is still drawn.
    st.is_inside &= !is_covered;
    let cur = match st.pointing {
        Some(p) if st.is_inside => rune::Cursor::Image(p.image),
        Some(_) => rune::Cursor::Default,
        None => cursor(st.cursor),
    };
    // The renderer turns the input method on wherever this is drawn. For a password it says so to the desktop, which
    // asks none; on macOS it has nobody to say it to, and there is no input method, as in our own password field.
    let caret = st.caret.filter(|c| st.has_keyboard && !(c.is_secret && cfg!(target_os = "macos")));
    drop(st);
    let mut e = el()
        .native_surface(&s.main, SurfaceFit::Fill)
        .surface_unscaled(true)
        .surface_anchor(Align::Start, Align::Start)
        .focusable(true)
        .cursor(cur)
        .pointer_buttons([rune::PointerButton::Secondary]);
    let s1 = s.clone();
    e = e.child(
        el().key(keys[0].clone())
            // From inside the border, out to the element's own box, which a frame covers whole.
            .pin(Some(-left), Some(-top), Some(-right), Some(-bottom))
            .inert()
            .on_layout_any(move |r: [f32; 4], tx: &mut Tx| {
                s1.laid_out(r[2], r[3], tx.scale());
                s1.lies_at(r, tx);
            }),
    );
    let s2 = s.clone();
    e = e.on_pointer_move_any(move |p: rune::PointerEvent, tx: &mut Tx| {
        // A move with a button held that is no drag of ours (the press that brought the window forward, a button
        // that drags nothing): where the pointer is from now on is not known.
        if p.pressing && !s2.state.lock().unwrap().is_dragged {
            s2.points_at(None, tx);
        }
        if !p.pressing {
            s2.state.lock().unwrap().is_dragged = false;
            s2.points_at(Some(Place { window: [p.window_x, p.window_y], at: [p.x, p.y], size: [p.w, p.h] }), tx);
            s2.send(Input::PointerMove { x: p.x, y: p.y, mods: mods(tx.mods()) });
        }
        tx.live_only();
    });
    let s3 = s.clone();
    e = e.on_hover_change_any(move |on: bool, tx: &mut Tx| {
        if !on {
            s3.points_at(None, tx);
            s3.send(Input::PointerLeave)
        }
        tx.live_only();
    });
    // The press that brings a window forward does nothing in a surface (D213): the producer hears no press,
    // drag or release of it. The renderer keeps a primary one from the drag below (`view.rs`), and still
    // counts it as the first of its run.
    let s9 = s.clone();
    e = e.on_any_press(move |_h: &mut Host, button: rune::PointerButton, p: rune::PointerEvent, tx: &mut Tx| {
        if is_to_front(button, tx) && (0.0..p.w).contains(&p.x) && (0.0..p.h).contains(&p.y) {
            s9.state.lock().unwrap().is_after_activation = true;
        }
        tx.live_only();
    });
    let s4 = s.clone();
    e = e.on_drag_any(move |d: &mut rune::Drag, tx: &mut Tx| {
        let button = match tx.button() {
            rune::PointerButton::Secondary => ks::Button::Secondary,
            rune::PointerButton::Middle => ks::Button::Middle,
            _ => ks::Button::Primary,
        };
        let m = mods(tx.mods());
        let (x, y) = (d.x, d.y);
        // A secondary one comes here, all of it marked.
        if is_to_front(tx.button(), tx) {
            return tx.live_only();
        }
        s4.points_at(Some(Place { window: d.window, at: [x, y], size: [d.w, d.h] }), tx);
        let clicks = {
            let mut st = s4.state.lock().unwrap();
            st.is_dragged = d.phase != rune::Phase::Up;
            st.is_after_activation &= d.clicks > 1;
            d.clicks.saturating_sub(u32::from(st.is_after_activation)).max(1)
        };
        match d.phase {
            rune::Phase::Down => s4.send(Input::Button { x, y, button, down: true, clicks, mods: m }),
            rune::Phase::Move => s4.send(Input::PointerMove { x, y, mods: m }),
            rune::Phase::Up => s4.send(Input::Button { x, y, button, down: false, clicks, mods: m }),
        }
        tx.live_only();
    });
    let s5 = s.clone();
    e = e.on_wheel(move |h: &mut Host, w: rune::WheelEvent, tx: &mut Tx| {
        let is_stroke = w.precise && !w.notch && !w.touch;
        let phase = if w.momentum {
            ks::WheelPhase::Momentum
        } else {
            match w.phase {
                rune::GesturePhase::Began => ks::WheelPhase::Began,
                rune::GesturePhase::Ended => ks::WheelPhase::Ended,
                _ => ks::WheelPhase::Moved,
            }
        };
        let input = Input::Wheel { x: w.x, y: w.y, dx: w.dx, dy: w.dy, precise: w.precise, phase, mods: mods(w.mods) };
        tx.live_only();
        let is_kept = if is_stroke && s5.client().is_some_and(|c| c.takes_free_strokes()) {
            s5.stroke(&w, input)
        } else {
            s5.send(input);
            true
        };
        if is_stroke && !w.momentum {
            if is_kept && w.phase == rune::GesturePhase::Ended {
                s5.lifted(w.x, w.y, mods(w.mods));
            }
            // Where the system sends no momentum, the kit makes it.
            crate::surface_glide::stroked(&s5, h.slot, &w, is_kept, tx);
        }
        is_kept
    });
    let s6 = s.clone();
    e = e.on_key(move |h: &mut Host, k: &rune::KeyEvent, tx: &mut Tx| {
        let Some((key, text)) = key(k) else { return false };
        if s6.client().is_some_and(|c| !c.takes_keys()) {
            return false;
        }
        // Copy, Cut and Paste are done by the app, not by the page: its engine gets no such key.
        if let Some(chord) = chord(k).filter(|_| s6.client().is_some_and(|c| c.takes_edits())) {
            match chord {
                Chord::Paste => s6.paste(tx),
                // A key that is held down is one press.
                Chord::Edit(edit) if !tx.key_repeat() => s6.edit(edit),
                Chord::Edit(_) => {}
            }
            tx.live_only();
            return true;
        }
        // Some keys are the window's though the page has the keyboard (docs/web-view.md): such a key goes on to
        // the window's commands, once, and the page hears nothing of it until it is let go. A key that the page
        // has already, and that only now makes the chord as it repeats, stays the page's.
        let name = crate::keys::key_name(k);
        let code = tx.physical_key();
        {
            let is_withheld = s6.state.lock().unwrap().withheld.as_ref().is_some_and(|w| w.is(code, &key));
            if tx.key_repeat() && is_withheld {
                tx.live_only();
                return true;
            }
            if !tx.key_repeat() {
                let is_silent = s6.state.lock().unwrap().is_silent;
                let is_windows = name.as_ref().is_some_and(|n| is_listed(h, "kept", n, k.mods) || is_silent && is_listed(h, "silent", n, k.mods));
                s6.state.lock().unwrap().withheld = is_windows.then(|| Pressed { code, key: key.clone() });
                if is_windows {
                    return false;
                }
            }
        }
        // Tab and Shift-Tab go to the page too; it hands focus back when it runs out of stops.
        // Every other key is the page's first, and comes back if nothing there uses it. One of the window's that
        // only now makes its chord, as it repeats, stays the page's.
        let press = name.filter(|name| !(tx.key_repeat() && is_listed(h, "kept", name, k.mods))).and_then(|name| s6.keeps(name, k.mods, tx.key_repeat()));
        s6.give(Input::Key { key, down: true, repeat: tx.key_repeat(), mods: mods(k.mods), native: scancode(code), text }, press);
        tx.live_only();
        true
    });
    let s7 = s.clone();
    e = e.on_key_up(move |_h: &mut Host, k: &rune::KeyEvent, tx: &mut Tx| {
        let Some((key, _)) = key(k) else { return false };
        let code = tx.physical_key();
        if s7.state.lock().unwrap().withheld.take_if(|w| w.is(code, &key)).is_none() {
            s7.send(Input::Key { key, down: false, repeat: false, mods: mods(k.mods), native: scancode(code), text: None });
        }
        tx.live_only();
        true
    });
    // A modifier pressed by itself is no key press of the renderer's: it is heard from the hardware. macOS's engine
    // wants another event for one, and gets none.
    if cfg!(target_os = "linux") {
        let s10 = s.clone();
        e = e.on_physical_input(move |_h: &mut Host, input: &rune::PhysicalInput, tx: &mut Tx| {
            match input {
                _ if s10.client().is_some_and(|c| !c.takes_keys()) => {}
                rune::PhysicalInput::Key { key, mods: m, pressed, repeat, .. } => s10.modifier(*key, mods(*m), *pressed, *repeat),
                rune::PhysicalInput::FocusLost => s10.lift_modifiers(),
                rune::PhysicalInput::Modifiers(_) => return false,
            }
            tx.live_only();
            false
        });
    }
    let s8 = s.clone();
    e = e.on_focus_change_any(move |on: bool, _tx: &mut Tx| s8.focused(on));
    if let Some([x, y, w, h]) = popup {
        // A box over the element's own cuts it off at the edges: whoever draws it chose the place, and what
        // is around the element is the app's.
        let list = el().absolute(x, y).w(w).h(h).native_surface(&s.popup, SurfaceFit::Fill).surface_unscaled(true).surface_anchor(Align::Start, Align::Start);
        e = e.child(el().key(format!("{node_key}-list-{id}")).pin(Some(-left), Some(-top), Some(-right), Some(-bottom)).inert().clip_rounded(0.0).child(list));
    }
    if let Some(caret) = caret {
        let [x, y, w, h] = held_in(caret.place, size);
        let purpose = if caret.is_secret { ImePurpose::Password } else { ImePurpose::Normal };
        e = e.child(el().key(keys[1].clone()).absolute(x - left, y - top).w(w).h(h).ime_cursor().ime_purpose(purpose));
    }
    e
}

/// Whether this press is the one that brought its window forward. A shell surface has no window to bring,
/// and on macOS a right press brings none: every one in a window behind is marked as activating, so to keep
/// them would be to keep the page's menu from that window until a left press.
fn is_to_front(button: rune::PointerButton, tx: &Tx) -> bool {
    let brings_none = cfg!(target_os = "macos") && button == rune::PointerButton::Secondary;
    crate::signals::is_activating(tx) && !crate::shell::active() && !brings_none
}

/// A place moved into a surface of this size, by its nearest edge. It is at least a point wide.
fn held_in([x, y, w, h]: [f32; 4], size: SurfaceSize) -> [f32; 4] {
    let side = |at: f32, long: f32, room: f32| {
        let long = long.min(room);
        (at.clamp(0.0, room - long), long)
    };
    let ((x, w), (y, h)) = (side(x, w.max(1.0), size.width), side(y, h, size.height));
    [x, y, w, h]
}

/// Whether the producer's picture is what the pointer shows over this surface (tests).
#[cfg(test)]
pub(crate) fn is_picture_shown(source: &str) -> bool {
    let s = get(source);
    let st = s.state.lock().unwrap();
    st.pointing.is_some() && st.is_inside
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) struct Nobody;

    impl SurfaceClient for Nobody {
        fn resized(&self, _size: SurfaceSize) {}
        fn input(&self, _input: Input) {}
    }

    /// Counts what it is told.
    #[derive(Default)]
    struct Told(AtomicU64);

    impl SurfaceClient for Told {
        fn resized(&self, _size: SurfaceSize) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
        fn input(&self, _input: Input) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn a_pointers_picture_goes_with_the_page_that_had_it() {
        let s = get("pointing");
        let picture = || CursorPicture::new(2, 2, [1, 1], 2.0, [64, 0, 128, 128].repeat(4)).unwrap();
        let has = || s.state.lock().unwrap().pointing.map(|p| (p.size, p.hot));
        let hold = s.clone().attach(Arc::new(Nobody));
        hold.cursor_picture(picture());
        assert_eq!(has(), Some(([1.0, 1.0], [0.5, 0.5])));
        hold.cursor(ks::Cursor::Text);
        assert_eq!(has(), None, "a named cursor takes its place");
        hold.cursor_picture(picture());
        hold.stop();
        assert_eq!(has(), None, "nothing stays of a page that has stopped");
        hold.cursor_picture(picture());
        assert_eq!(has(), None, "and nothing comes after its end");
        let hold = s.clone().attach(Arc::new(Nobody));
        hold.cursor_picture(picture());
        s.clone().attach(Arc::new(Nobody));
        assert_eq!(has(), None, "nor of the one before");
        assert_eq!(straight_rgba(&[64, 0, 128, 128, 9, 9, 9, 0]), [255, 0, 128, 128, 0, 0, 0, 0]);
    }

    #[test]
    fn a_pictures_box_is_looked_at_from_corner_to_corner() {
        let pointing = Pointing { image: CursorImage::rgba(1, 1, &[0; 4], [0, 0], 1.0).unwrap(), size: [32.0, 128.0], hot: [4.0, 6.0] };
        let place = |x: f32, y: f32| Place { window: [x + 10.0, y + 10.0], at: [x, y], size: [300.0, 200.0] };
        assert!(lies_within(pointing, place(4.0, 6.0)) && lies_within(pointing, place(272.0, 78.0)));
        for (x, y) in [(3.9, 100.0), (100.0, 5.9), (272.1, 100.0), (100.0, 78.1)] {
            assert!(!lies_within(pointing, place(x, y)), "{x} {y}");
        }
        let points = looked_at(pointing, [100.0, 100.0]);
        let (xs, ys): (Vec<f32>, Vec<f32>) = points.iter().map(|[x, y]| (*x, *y)).unzip();
        let ends = |v: &[f32]| (v.iter().copied().fold(f32::MAX, f32::min), v.iter().copied().fold(f32::MIN, f32::max));
        assert_eq!((ends(&xs), ends(&ys)), ((96.25, 127.75), (94.25, 221.75)));
        assert_eq!(points.len(), 4 * 12, "no two farther apart than {APART}");
    }

    /// A page's surface as the app has it drawn, with a picture for the pointer: at the corner of the window,
    /// 200 by 300, and `over` it whatever the check lays there.
    fn pointed(source: &'static str, over: Option<&'static str>) -> (rune::Runtime<Host>, Arc<dyn SurfaceHold>) {
        thread_local!(static SCENE: Cell<(&'static str, Option<&'static str>)> = const { Cell::new(("", None)) });
        fn view(_: &Host, _: &mut rune::Cx<Host>) -> rune::El {
            let (source, over) = SCENE.get();
            let page = element(1, "kit-1", source, [0.0; 4], false).size(200.0, 300.0);
            let over = over.map(|other| element(2, "kit-2", other, [0.0; 4], false).absolute(100.0, 0.0).size(100.0, 300.0));
            rune::el().key("root").size(400.0, 300.0).child(page).children(over)
        }
        SCENE.set((source, over));
        let hold = get(source).attach(Arc::new(Nobody));
        hold.cursor_picture(CursorPicture::new(8, 8, [0, 0], 1.0, vec![255; 256]).unwrap());
        let mut rt = rune::Runtime::new(Host::default(), view, (400.0, 300.0), rune::Env::new(false, 1.0));
        rt.frame(0.0);
        (rt, hold)
    }

    /// The pointer moved, and the frame that hands that on.
    fn moves(rt: &mut rune::Runtime<Host>, x: f32, y: f32) {
        rt.pointer_move(x, y);
        rt.frame(0.016);
    }

    fn presses(rt: &mut rune::Runtime<Host>, x: f32, y: f32) {
        rt.pointer_down(x, y);
        rt.frame(0.016);
    }

    /// The app's own names may end as a page's does: only its own box and caret are this surface's.
    #[test]
    fn another_surface_over_a_pages_is_not_the_pages_own() {
        let (mut rt, _hold) = pointed("web", Some("a-web"));
        moves(&mut rt, 50.0, 50.0);
        assert!(is_picture_shown("web"));
        moves(&mut rt, 96.0, 50.0);
        assert!(!is_picture_shown("web"), "the box hangs over the other surface");
    }

    #[test]
    fn a_picture_is_the_arrow_once_the_pointer_moves_with_a_press_that_drags_nothing() {
        use rune_core::input_scope::press_activation::{PlatformActivation, scope};
        let (mut rt, _hold) = pointed("front", None);
        moves(&mut rt, 50.0, 50.0);
        assert!(is_picture_shown("front"));
        // The press that brings the window forward.
        let _front = scope(PlatformActivation::Activating);
        presses(&mut rt, 50.0, 50.0);
        moves(&mut rt, 197.0, 50.0);
        assert!(!is_picture_shown("front"), "its box hangs over the edge, and nothing says where it is");
    }

    #[test]
    fn a_picture_that_was_covered_waits_for_the_pointer() {
        let (mut rt, _hold) = pointed("covered", None);
        moves(&mut rt, 50.0, 50.0);
        assert!(is_picture_shown("covered"));
        element(1, "kit-1", "covered", [0.0; 4], true);
        assert!(!is_picture_shown("covered"), "something of ours was open over it");
        moves(&mut rt, 51.0, 50.0);
        assert!(is_picture_shown("covered"));
    }

    /// What a producer puts on a surface.
    fn shown(s: &RuneSurface) -> (u64, Option<[f32; 4]>, ks::Cursor, Option<Caret>) {
        let st = s.state.lock().unwrap();
        (st.frames, st.popup, st.cursor, st.caret)
    }

    const PLACE: Option<[f32; 4]> = Some([1.0, 2.0, 3.0, 4.0]);
    const CARET: Option<Caret> = Some(Caret { place: [1.0, 2.0, 3.0, 4.0], is_secret: false });

    fn show_all(hold: &Arc<dyn SurfaceHold>) {
        hold.popup(PLACE);
        hold.cursor(ks::Cursor::Text);
        hold.caret(CARET);
        for layer in [Layer::Main, Layer::Popup] {
            hold.present(layer, Frame { handle: FrameHandle::Bgra { data: &[0; 4], stride: 4 }, width: 1, height: 1, alpha: Alpha::Opaque, form: Default::default() }, None);
        }
    }

    #[test]
    fn a_surface_is_one_producers_at_a_time() {
        let s = get("one-at-a-time");
        let first = s.clone().attach(Arc::new(Nobody));
        show_all(&first);
        assert_eq!(shown(&s), (2, PLACE, ks::Cursor::Text, CARET));
        let second = s.clone().attach(Arc::new(Nobody));
        let nothing = (2, None, ks::Cursor::Default, None);
        assert_eq!(shown(&s), nothing, "the second starts with nothing of the first");
        show_all(&first);
        assert_eq!(shown(&s), nothing, "nor does it get any later");
        show_all(&second);
        first.end();
        assert_eq!(shown(&s), (4, PLACE, ks::Cursor::Text, CARET), "whoever has the surface no more ends nothing");
        assert!(s.client().is_some());
        second.end();
        assert_eq!(shown(&s), (4, None, ks::Cursor::Default, None));
        assert!(s.client().is_none());
    }

    /// A page that stopped has a size and a keyboard's focus still, for the one that comes after it.
    #[test]
    fn a_hold_that_is_stopped_hears_on_and_shows_nothing_more() {
        let s = get("stopped");
        let client = Arc::new(Told::default());
        let hold = s.clone().attach(client.clone());
        show_all(&hold);
        hold.stop();
        let nothing = (2, None, ks::Cursor::Default, None);
        assert_eq!(shown(&s), nothing);
        show_all(&hold);
        assert_eq!(shown(&s), nothing, "nor any later");
        s.inject(Input::Focus { on: true });
        s.inject_layout(10.0, 10.0, 1.0);
        assert_eq!(client.0.load(Ordering::SeqCst), 2);
        // One that has the surface no more stops nobody.
        let next = s.clone().attach(Arc::new(Nobody));
        show_all(&next);
        hold.stop();
        assert_eq!(shown(&s), (4, PLACE, ks::Cursor::Text, CARET));
    }

    /// Also one whose hold is stopped: the view of a page that is gone is closed after it.
    #[test]
    fn whoever_leaves_a_surface_is_told_nothing_more() {
        let s = get("left");
        let [client, another] = [(); 2].map(|()| Arc::new(Told::default()));
        for is_stopped in [true, false] {
            let hold = s.clone().attach(client.clone());
            show_all(&hold);
            if is_stopped {
                hold.stop();
            }
            s.leave(&*another);
            assert!(s.client().is_some(), "it was not that one's");
            let pictures = shown(&s).0;
            s.leave(&*client);
            show_all(&hold);
            assert_eq!(shown(&s), (pictures, None, ks::Cursor::Default, None));
            assert!(s.client().is_none());
        }
    }

    #[test]
    fn a_size_that_is_no_number_is_told_to_nobody() {
        let s = get("no-number");
        let client = Arc::new(Told::default());
        let _hold = s.clone().attach(client.clone());
        for [w, h, scale] in [[f32::NAN, 1.0, 1.0], [1.0, f32::INFINITY, 1.0], [1.0, 1.0, f32::NEG_INFINITY]] {
            s.inject_layout(w, h, scale);
        }
        assert!(client.0.load(Ordering::SeqCst) == 0 && s.size().is_none());
        s.inject_layout(1.0, 1.0, 1.0);
        assert!(client.0.load(Ordering::SeqCst) == 1 && s.size().is_some());
    }

    /// One thread puts on the surface what it can, and another gives the surface up.
    #[test]
    fn nothing_comes_once_a_hold_has_ended() {
        let s = get("ended");
        for round in 0..1000 {
            let hold = s.clone().attach(Arc::new(Nobody));
            let before = shown(&s).0;
            let (is_over, turns) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicU64::new(0)));
            let floods = std::thread::spawn({
                let (hold, is_over, turns) = (hold.clone(), is_over.clone(), turns.clone());
                move || {
                    while !is_over.load(Ordering::SeqCst) {
                        show_all(&hold);
                        turns.fetch_add(1, Ordering::SeqCst);
                    }
                }
            });
            while shown(&s).0 == before {
                std::hint::spin_loop();
            }
            hold.end();
            let after = shown(&s);
            assert_eq!((after.1, after.2, after.3), (None, ks::Cursor::Default, None), "round {round}");
            let turn = turns.load(Ordering::SeqCst);
            while turns.load(Ordering::SeqCst) < turn + 2 {
                std::hint::spin_loop();
            }
            assert_eq!(shown(&s), after, "round {round}");
            is_over.store(true, Ordering::SeqCst);
            floods.join().unwrap();
        }
    }

    /// Whoever ends a hold waits for what is being put on the surface just then.
    #[test]
    fn nobody_ends_a_hold_in_the_middle() {
        let s = get("in-the-middle");
        let hold = s.clone().attach(Arc::new(Nobody));
        let same = Hold::new(s.clone(), *s.holder.lock().unwrap());
        let (tell, told) = std::sync::mpsc::channel();
        let ends = same.has(|_| {
            let ends = std::thread::spawn(move || {
                hold.end();
                tell.send(()).ok();
            });
            assert!(told.recv_timeout(std::time::Duration::from_millis(200)).is_err(), "it had ended");
            ends
        });
        ends.unwrap().join().unwrap();
        assert!(same.has(|_| ()).is_none());
    }

    /// A producer that writes down the wheel it is given, and says of each stroke what it is told to.
    #[derive(Default)]
    struct Strokes {
        heard: Mutex<Vec<String>>,
        is_free: AtomicBool,
        is_deaf: AtomicBool,
    }

    impl SurfaceClient for Strokes {
        fn resized(&self, _size: SurfaceSize) {}
        fn input(&self, input: Input) {
            if let Input::Wheel { dx, dy, phase, .. } = input {
                self.heard.lock().unwrap().push(format!("{phase:?} {dx} {dy}"));
            }
        }
        fn takes_free_strokes(&self) -> bool {
            !self.is_deaf.load(Ordering::SeqCst)
        }
        fn is_free_stroke(&self, movement: Input) -> bool {
            self.input(movement);
            self.heard.lock().unwrap().push("asked".into());
            self.is_free.load(Ordering::SeqCst)
        }
    }

    thread_local! {
        /// The wheel that reached what is around the surface.
        static AROUND: std::cell::RefCell<Vec<String>> = std::cell::RefCell::default();
    }

    /// A surface in an element that keeps every movement it hears, and none of a start that moves nothing: what
    /// the page saw of the wheel, and what came around it.
    fn strokes(name: &'static str, is_free: bool, is_deaf: bool, events: &[(rune::GesturePhase, f32, f32, bool)]) -> (Vec<String>, Vec<String>) {
        stroked(name, is_free, is_deaf, |rt| {
            for &(phase, dx, dy, momentum) in events {
                fingers(rt, phase, dx, dy, momentum);
                rt.frame(0.016);
            }
        })
    }

    /// One wheel event at the surface, as the window hands it on: it is heard at the next frame.
    fn fingers(rt: &mut rune::Runtime<Host>, phase: rune::GesturePhase, dx: f32, dy: f32, momentum: bool) {
        rt.wheel_event(rune::WheelEvent::new(dx, dy).at(50.0, 50.0).phase(phase).precise(true).momentum(momentum));
    }

    /// The same surface and what is around it, driven by `drive`.
    fn stroked(name: &'static str, is_free: bool, is_deaf: bool, drive: impl FnOnce(&mut rune::Runtime<Host>)) -> (Vec<String>, Vec<String>) {
        fn view(h: &Host, _: &mut rune::Cx<Host>) -> El {
            // None once a test has taken the surface out of the window.
            let Some(name) = h.tree().nodes.get(&1).and_then(|n| n.props.source.clone()) else { return el() };
            let around = el().size(200.0, 100.0).on_wheel(|_: &mut Host, w: rune::WheelEvent, _: &mut Tx| {
                AROUND.with_borrow_mut(|a| a.push(format!("{}{:?} {} {}", if w.momentum { "glide " } else { "" }, w.phase, w.dx, w.dy)));
                w.dx != 0.0 || w.dy != 0.0
            });
            around.child(element(1, "k", &name, [0.0; 4], false).size(200.0, 100.0))
        }
        let mut said = None;
        rune::credentials::scoped_headless(|| {
            AROUND.take();
            let client = Arc::new(Strokes { is_free: is_free.into(), is_deaf: is_deaf.into(), ..Strokes::default() });
            let _hold = get(name).attach(client.clone());
            let host = Host::default();
            let batch = format!(r#"{{"ops":[["c",1,"surface",{{"source":"{name}"}}],["a",0,1,0]]}}"#);
            host.program.apply(kit_core::protocol::decode_batch(&batch).unwrap().ops);
            fn steps(h: &mut Host, now: f64, tx: &mut Tx) -> bool {
                crate::surface_glide::poll(h, now, tx);
                false
            }
            let spec = rune::AppSpec::<Host> { poll: Some(steps), ..rune::AppSpec::new("strokes", (200.0, 100.0), Host::default, view) };
            // The momentum is the system's, but where a test says that it is ours to make.
            crate::surface_glide::leave_to_the_system(true);
            let mut rt = rune::App::new(spec).presence_opt_in(true).headless_runtime((200.0, 100.0), rune::Env::new(false, 1.0));
            rt.update(move |s, _tx| *s = host);
            rt.frame(0.0);
            rt.pointer_move(50.0, 50.0);
            drive(&mut rt);
            said = Some((std::mem::take(&mut *client.heard.lock().unwrap()), AROUND.take()));
        });
        said.unwrap()
    }

    use rune::GesturePhase::{Began, Ended, Moved};

    /// The system's momentum, which the window's hook takes before any element (`glided`), goes to the surface
    /// whose stroke lifted, after the lift, however late the frame that hands the fingers' events over.
    #[test]
    fn the_systems_momentum_follows_the_fingers_into_a_surface() {
        for is_late in [false, true] {
            let (page, _) = stroked("glides", false, true, |rt| {
                fingers_began();
                for (phase, dy) in [(Began, 0.0), (Moved, -30.0), (Ended, 0.0)] {
                    fingers(rt, phase, 0.0, dy, false);
                    if !is_late {
                        rt.frame(0.016);
                    }
                }
                glided(0.0, -20.0, Began);
                rt.frame(0.016);
                glided(0.0, -10.0, Moved);
                glided(0.0, 0.0, Ended);
                rt.frame(0.016);
            });
            assert_eq!(page, ["Began 0 0", "Moved 0 -30", "Ended 0 0", "MomentumBegan 0 -20", "Momentum 0 -10", "MomentumEnded 0 0"], "late: {is_late}");
        }
    }

    /// A stroke that is not the surface's leaves it the momentum of none, and so does a new one.
    #[test]
    fn momentum_of_a_stroke_the_surface_let_go_is_not_its() {
        let (page, _) = stroked("lets-go", true, false, |rt| {
            fingers_began();
            for (phase, dx) in [(Began, 0.0), (Moved, 8.0), (Ended, 0.0)] {
                fingers(rt, phase, dx, 0.0, false);
                rt.frame(0.016);
            }
            glided(5.0, 0.0, Began);
            fingers_began();
            glided(5.0, 0.0, Moved);
        });
        assert_eq!(page, ["Began 0 0", "Moved 8 0", "asked", "Ended 0 0"]);
    }

    /// A flick up over the surface, then what `after` does: what the page was given after the fingers' own
    /// events, and whether a glide is still under way at the end.
    #[cfg(not(target_os = "macos"))]
    fn flicked(name: &'static str, after: impl FnOnce(&mut rune::Runtime<Host>)) -> (Vec<String>, bool) {
        let mut is_gliding = true;
        let (mut page, _) = stroked(name, false, true, |rt| {
            crate::surface_glide::leave_to_the_system(false);
            fingers(rt, Began, 0.0, 0.0, false);
            rt.frame(0.016);
            for (phase, dy) in [(Moved, -20.0), (Moved, -20.0), (Moved, -20.0), (Ended, 0.0)] {
                fingers(rt, phase, 0.0, dy, false);
                rt.frame(0.016);
            }
            after(rt);
            is_gliding = crate::surface_glide::is_gliding();
        });
        page.drain(..5);
        (page, is_gliding)
    }

    #[cfg(not(target_os = "macos"))]
    fn frames(rt: &mut rune::Runtime<Host>, n: usize) {
        for _ in 0..n {
            rt.frame(0.016);
        }
    }

    /// Where the system sends no momentum (Linux), the kit makes it: its start, one movement a frame, its end,
    /// and no frame more.
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn a_flick_over_a_surface_glides_where_the_system_sends_no_momentum() {
        let (page, is_gliding) = flicked("glides-on", |rt| frames(rt, 600));
        assert!(!is_gliding);
        assert_eq!(page.last().map(String::as_str), Some("MomentumEnded 0 0"));
        assert!(page[0].starts_with("MomentumBegan 0 -"), "{page:?}");
        assert!(page[1..page.len() - 1].iter().all(|e| e.starts_with("Momentum 0 -")), "{page:?}");
        let went: f32 = page.iter().map(|e| e.rsplit(' ').next().unwrap().parse::<f32>().unwrap()).sum();
        assert!(went < -100.0, "{went}");
    }

    /// Each thing that ends it: what the page hears then, and that nothing comes after.
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn what_stops_a_surfaces_glide() {
        fn stopped(name: &'static str, how: impl FnOnce(&mut rune::Runtime<Host>)) {
            let (page, is_gliding) = flicked(name, |rt| {
                frames(rt, 5);
                assert!(crate::surface_glide::is_gliding());
                how(rt);
                frames(rt, 2);
                assert!(!crate::surface_glide::is_gliding(), "{name}");
                frames(rt, 50);
            });
            assert!(!is_gliding, "{name}");
            assert!(page.len() < 12, "{name}: {page:?}");
            assert!(page.iter().any(|e| e == "MomentumEnded 0 0"), "{name}: {page:?}");
        }
        // What the window's hook calls for a new touch, a press, a key and a wheel's click (platform.rs).
        stopped("stop-asked", |_| crate::surface_glide::stop());
        stopped("stop-touch", |rt| fingers(rt, Began, 0.0, 0.0, false));
        stopped("stop-another-document", |_| {
            let s = get("stop-another-document");
            let hold = Hold::new(s.clone(), *s.holder.lock().unwrap());
            hold.moved_on();
        });
        stopped("stop-gone", |rt| rt.update(|h, _| h.program.apply(kit_core::protocol::decode_batch(r#"{"ops":[["d",0,1]]}"#).unwrap().ops)));
    }

    /// No glide: fingers that rest before they lift, a mouse wheel, a gesture the system cancelled.
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn what_gives_a_surface_no_glide() {
        let gave = |name: &'static str, is_free: bool, drive: fn(&mut rune::Runtime<Host>)| {
            let (page, _) = stroked(name, is_free, !is_free, |rt| {
                crate::surface_glide::leave_to_the_system(false);
                drive(rt);
                rt.frame(0.016);
                assert!(!crate::surface_glide::is_gliding(), "{name}");
                frames(rt, 10);
            });
            assert!(page.iter().all(|e| !e.starts_with("Momentum")), "{name}: {page:?}");
        };
        gave("rests", false, |rt| {
            for (phase, dy) in [(Began, 0.0), (Moved, -20.0), (Moved, -20.0)] {
                fingers(rt, phase, 0.0, dy, false);
                rt.frame(0.016);
            }
            frames(rt, 20);
            fingers(rt, Ended, 0.0, 0.0, false);
        });
        gave("wheel", false, |rt| {
            for _ in 0..3 {
                rt.wheel_event(rune::WheelEvent::new(0.0, -40.0).at(50.0, 50.0));
                rt.frame(0.016);
            }
        });
        // Sideways, and the page has no use for it.
        gave("lets-go-on", true, |rt| {
            for (phase, dx) in [(Began, 0.0), (Moved, 20.0), (Moved, 20.0), (Ended, 0.0)] {
                fingers(rt, phase, dx, 0.0, false);
                rt.frame(0.016);
            }
        });
        // The system's own momentum stays the only one.
        gave("systems", false, |rt| {
            crate::surface_glide::leave_to_the_system(true);
            for (phase, dy) in [(Began, 0.0), (Moved, -20.0), (Moved, -20.0), (Ended, 0.0)] {
                fingers(rt, phase, 0.0, dy, false);
                rt.frame(0.016);
            }
        });
    }

    /// Fingers that go right and then up and down, lift, and glide.
    const SIDEWAYS: &[(rune::GesturePhase, f32, f32, bool)] =
        &[(Began, 0.0, 0.0, false), (Moved, 8.0, 1.0, false), (Moved, 1.0, 30.0, false), (Ended, 0.0, 0.0, false), (Moved, 5.0, 0.0, true)];

    #[test]
    fn a_free_stroke_is_for_what_is_around_from_its_first_movement() {
        let (page, around) = strokes("free", true, false, SIDEWAYS);
        assert_eq!(page, ["Began 0 0", "Moved 8 1", "asked", "Ended 0 0"], "the page hears no more of it");
        assert_eq!(around, ["Began 0 0", "Moved 8 1", "Moved 1 30", "Ended 0 0", "glide Moved 5 0"]);
    }

    #[test]
    fn a_stroke_that_the_page_has_a_use_for_stays_the_pages() {
        let (page, around) = strokes("kept", false, false, SIDEWAYS);
        assert_eq!(page, ["Began 0 0", "Moved 8 1", "asked", "Moved 1 30", "Ended 0 0", "Momentum 5 0"]);
        assert_eq!(around, ["Began 0 0"]);
    }

    #[test]
    fn an_upright_stroke_and_a_page_nobody_watches_wait_for_nothing() {
        let upright = &[(Began, 0.0, 0.0, false), (Moved, 1.0, 8.0, false), (Moved, 30.0, 0.0, false), (Ended, 0.0, 0.0, false)];
        let (page, around) = strokes("upright", true, false, upright);
        assert_eq!(page, ["Began 0 0", "Moved 1 8", "Moved 30 0", "Ended 0 0"], "decided once, at the first movement");
        assert_eq!(around, ["Began 0 0"]);
        let (page, around) = strokes("deaf", true, true, SIDEWAYS);
        assert_eq!(page, ["Began 0 0", "Moved 8 1", "Moved 1 30", "Ended 0 0", "Momentum 5 0"]);
        assert_eq!(around, [""; 0], "as before there were strokes");
    }

    #[test]
    fn a_stroke_that_starts_with_a_movement_is_asked_about_at_once() {
        let (page, around) = strokes("moving", true, false, &[(Began, -8.0, 0.0, false), (Ended, 0.0, 0.0, false)]);
        assert_eq!(page, ["Began -8 0", "asked", "Ended 0 0"]);
        assert_eq!(around, ["Began -8 0", "Ended 0 0"]);
    }

    /// Writes down what an input method made, and what came between.
    #[derive(Default)]
    struct Writes(Mutex<Vec<String>>);

    impl SurfaceClient for Writes {
        fn resized(&self, _size: SurfaceSize) {}
        fn input(&self, input: Input) {
            self.0.lock().unwrap().push(match input {
                Input::Compose { text, cursor, parts } => {
                    let parts = parts.iter().map(|p| format!(" {}-{}{}", p.from, p.to, if p.is_chosen { "!" } else { "" }));
                    format!("composes {text:?} {cursor}{}", parts.collect::<String>())
                }
                Input::Commit { text } => format!("writes {text:?}"),
                Input::Key { key, down: true, .. } => format!("{key:?}"),
                Input::Focus { on } => format!("focus {on}"),
                _ => return,
            });
        }
    }

    impl Writes {
        fn take(&self) -> Vec<String> {
            std::mem::take(&mut *self.0.lock().unwrap())
        }
    }

    /// A window of one surface, which has the keyboard, and one field of the app's.
    fn window(surface: &str) -> rune::Runtime<Host> {
        let host = Host::default();
        let batch = format!(
            r#"{{"ops":[["c",1,"view",{{}}],["c",2,"surface",{{"source":"{surface}","tw":{{"w":200,"h":100}}}}],["c",3,"input",{{"tw":{{"w":200,"h":30}}}}],["a",1,2,0],["a",1,3,1],["a",0,1,0]]}}"#
        );
        host.program.apply(kit_core::protocol::decode_batch(&batch).unwrap().ops);
        let spec = rune::AppSpec::<Host>::new("typing", (200.0, 200.0), Host::default, crate::view::view);
        let mut rt = rune::App::new(spec).presence_opt_in(true).on_ime(composed).headless_runtime((200.0, 200.0), rune::Env::new(false, 1.0));
        rt.update(move |s, _tx| *s = host);
        rt.frame(0.0);
        focus(&mut rt, 2);
        rt
    }

    fn focus(rt: &mut rune::Runtime<Host>, node: NodeId) {
        rt.update(move |h, tx| {
            let key = h.tree().nodes[&node].key.clone();
            tx.focus(key, false)
        });
        rt.frame(0.0);
        rt.frame(0.0);
    }

    fn composition(text: &str, cursor: usize) -> Ime {
        Ime::Preedit(text.into(), Some((cursor, cursor)), Vec::new())
    }

    #[test]
    fn an_input_method_is_on_where_the_surface_takes_text_and_has_the_keyboard() {
        rune::credentials::scoped_headless(|| {
            let s = get("where");
            let client = Arc::new(Writes::default());
            let hold = s.clone().attach(client.clone());
            let mut rt = window("where");
            assert_eq!((client.take(), rt.ime_area()), (vec!["focus true".to_string()], None), "nothing in it takes text");
            // The renderer's own frame, as there is no window that a change could wake.
            let told = |rt: &mut rune::Runtime<Host>, caret: Option<Caret>| {
                hold.caret(caret);
                rt.update(|_, _| {});
                rt.frame(0.0);
                rt.ime_area()
            };
            let caret = |is_secret: bool| Some(Caret { place: [20.0, 30.0, 1.0, 16.0], is_secret });
            assert_eq!(told(&mut rt, caret(false)), Some([20.0, 30.0, 1.0, 16.0]));
            assert_eq!(rt.ime_purpose(), ImePurpose::Normal);
            let is_on = told(&mut rt, caret(true)).is_some();
            assert_eq!((is_on, rt.ime_purpose()), if cfg!(target_os = "macos") { (false, ImePurpose::Normal) } else { (true, ImePurpose::Password) });
            assert_eq!(told(&mut rt, None), None);
            told(&mut rt, caret(false));
            focus(&mut rt, 3);
            assert_eq!(client.take(), ["focus false"]);
            assert_ne!(rt.ime_area(), Some([20.0, 30.0, 1.0, 16.0]), "the app's own field has the keyboard");
        });
    }

    #[test]
    fn what_is_composed_goes_to_the_surface() {
        rune::credentials::scoped_headless(|| {
            let s = get("composes");
            let client = Arc::new(Writes::default());
            let hold = s.clone().attach(client.clone());
            hold.caret(CARET);
            let mut rt = window("composes");
            client.take();
            rt.ime(composition("né", 3));
            // As a commit comes on both systems: the composition is emptied first.
            rt.ime(composition("", 0));
            rt.ime(Ime::Commit("né!".into()));
            rt.frame(0.0);
            assert_eq!(client.take(), [r#"composes "né" 2"#, r#"writes "né!""#], "never taken back in between");
            // Text without a composition, as from a list of emoji.
            rt.ime(Ime::Commit("🎉".into()));
            rt.frame(0.0);
            assert_eq!(client.take(), [r#"writes "🎉""#]);
            // One that is given up is told before the next thing.
            rt.ime(composition("´", 2));
            rt.ime(composition("", 0));
            rt.ime(composition("", 0));
            rt.frame(0.0);
            s.inject(Input::Key { key: ks::Key::Enter, down: true, repeat: false, mods: ks::Mods::default(), native: 0, text: None });
            assert_eq!(client.take(), [r#"composes "´" 1"#, r#"composes "" 0"#, "Enter"]);
        });
    }

    #[test]
    fn a_composition_ends_in_the_surface_it_began_in() {
        rune::credentials::scoped_headless(|| {
            let s = get("ends");
            let client = Arc::new(Writes::default());
            let hold = s.clone().attach(client.clone());
            hold.caret(CARET);
            let mut rt = window("ends");
            rt.ime(composition("に", 3));
            rt.frame(0.0);
            focus(&mut rt, 3);
            rt.ime(composition("", 0));
            client.take();
            rt.ime(Ime::Commit("日".into()));
            rt.ime(Ime::Commit("本".into()));
            rt.frame(0.0);
            assert_eq!(client.take(), [r#"writes "日""#], "the second is the field's");
        });
    }

    #[test]
    fn a_caret_is_on_its_surface() {
        let size = SurfaceSize { width: 100.0, height: 50.0, scale: 1.0 };
        for (asked, held) in [
            ([10.0, 20.0, 0.0, 12.0], [10.0, 20.0, 1.0, 12.0]),
            ([-300.0, 900.0, 2.0, 12.0], [0.0, 38.0, 2.0, 12.0]),
            ([1e6, -1e6, 1e6, 1e6], [0.0, 0.0, 100.0, 50.0]),
        ] {
            assert_eq!(held_in(asked, size), held);
        }
        assert_eq!(held_in([1.0; 4], SurfaceSize::default()), [0.0; 4], "one that was never laid out");
    }
}
