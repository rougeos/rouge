//! Image elements (`kit_core::image`, `docs/images.md`), drawn with the renderer's picture
//! library: it reads and decodes on its own decoder threads, never in a view or a frame, and
//! decodes straight to the size asked for. The size asked for is the element's laid-out box at
//! the display's scale ([`kit_core::image::target`]), so a 5K wallpaper on a 1440p display is
//! held at 1440p. A picture's copy in memory is dropped once it is on the GPU (it is decoded
//! again from its source if the GPU loses it), and no smaller levels are built: a picture is
//! drawn at the size it was decoded for, or decoded again.
//!
//! Until its first picture can be drawn, and when one fails, the element draws its style alone. When
//! the renderer has settled one, it calls the cache's waker; the view runs again ([`revision`]) and
//! the element's `load` or `loadfailed` event goes out. An element that is given another picture, or
//! whose picture is decoded again for a larger box, keeps the one it draws until the new one can take
//! its place ([`Entry::drawn`]).
//!
//! On a GPU, a picture with a side over [`APART`] pixels is not there yet once it is decoded: the
//! renderer puts it on the GPU on a thread of its own, and leaves it out of the frames until then. So
//! it is asked for there, and told as shown only once it is there ([`can_be_drawn`], T1146): the
//! renderer's thread wakes us as it ends. [`UPLOAD_LIMIT`] is for one that never does.
//!
//! When one fails, what kind of failure it is (`notFound`, `corrupt`, ...) is found out from the
//! source itself, on a thread of its own ([`classify`]): the renderer's error is text, and only
//! says as a fact whether a file was missing.
//!
//! A box that keeps changing size (a window being resized) is decoded for again once it has been
//! still for [`ki::RESIZE_SETTLE_MS`]: one timer at most is pending for all pictures ([`arm`]).
//!
//! The renderer tells an element its box under the element's key (its test id, in its place), and
//! again only when the box moves. A node that takes the key and the box of one that has left is told
//! nothing, so the box last told is kept by key ([`BOXES`]): a new element asks for its picture at
//! once, for that box, and asks again if the layout then gives it another (T672).
//!
//! The pictures, their cache and the elements' entries live on the thread that builds the view.
//!
//! Pixels decoded elsewhere ([`Source::Pixels`]) take none of this: they are drawn by the frame
//! that builds the element, from the core's one copy ([`pixels`]). An element's entry then only
//! says its state and its event.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use kit_core::NodeId;
use kit_core::image::{self as ki, FailKind, Fit, Found, Place, Source, State};
use kit_core::protocol::{Event, listen};
use kit_core::style::Style;
use rune::image::{Image as Picture, ImageCache, ImageLimits};
use rune::{Align, El, Pixels, SurfaceFit, Tx, el};

use crate::HANDLE;
use crate::view::Host;

/// A box as laid out, in points, and the display's scale.
type Laid = ([f32; 2], f32);

/// A picture with a side over this many pixels goes to the GPU apart from the frames. The renderer's
/// own limit.
const APART: u32 = rune_image::STANDALONE_IMAGE_THRESHOLD;

/// How long a decoded picture is waited for on its way to the GPU: one of 24 megapixels takes a
/// fraction of it. Past it the picture is told as shown all the same, and the renderer draws it as
/// soon as it can.
const UPLOAD_LIMIT: Duration = Duration::from_secs(2);

/// While pictures are on their way to the GPU, they are looked at again this often, in case the
/// thread that takes them there ended without a word. No longer than a box is waited for: one timer
/// serves both ([`arm`]).
const UPLOAD_LOOK: Duration = Duration::from_millis(ki::RESIZE_SETTLE_MS);

/// What an element draws.
#[derive(Clone)]
enum Drawn {
    Picture(Picture),
    /// Decoded elsewhere, and their size.
    Pixels(Pixels, [u32; 2]),
}

impl Drawn {
    /// What the renderer draws, and the picture's own size.
    fn parts(&self) -> (Pixels, Option<[f32; 2]>) {
        match self {
            Drawn::Picture(p) => (p.pixels().clone(), p.intrinsic_size()),
            Drawn::Pixels(p, size) => (p.clone(), Some(size.map(|v| v as f32))),
        }
    }
}

struct Entry {
    spec: ki::Image,
    key: String,
    listens: u32,
    /// The box as last laid out.
    laid: Option<Laid>,
    /// The picture was asked for while the view was built, for the box of the layout before it: a
    /// box that this layout changes is decoded for at once, not once it has been still.
    is_early: bool,
    /// When the box last took a size other than the one held.
    moved: Option<Instant>,
    /// The size asked for, in device pixels, and the picture.
    held: Option<[u32; 2]>,
    picture: Option<Picture>,
    /// What the element draws: the last picture that could be drawn. It stays until the one asked for
    /// can be, or has failed.
    drawn: Option<Drawn>,
    /// Since when the picture asked for is decoded and on its way to the GPU.
    uploading: Option<Instant>,
    state: State,
    reported: bool,
    /// How many times a picture has been asked for: a failure's kind, found out on another thread,
    /// is kept only if no other picture has been asked for since.
    asked: u64,
    /// A failure's kind is being found out.
    classifying: bool,
}

thread_local! {
    static ENTRIES: RefCell<HashMap<NodeId, Entry>> = RefCell::default();
    /// The box the renderer last told under each key an image element has.
    static BOXES: RefCell<HashMap<String, Laid>> = RefCell::default();
    static CACHE: ImageCache = ImageCache::new(Arc::new(wake));
}

static REVISION: AtomicU64 = AtomicU64::new(0);

/// Failures whose kind has been found out: the node, the entry's `asked` then, the kind.
static CLASSIFIED: Mutex<Vec<(NodeId, u64, FailKind)>> = Mutex::new(Vec::new());

/// A settle timer is pending ([`arm`]), and how many have been started (`KIT_IMAGE_TRACE`).
static TIMER: AtomicBool = AtomicBool::new(false);
static TIMERS: AtomicU64 = AtomicU64::new(0);

/// The limits a picture is decoded under.
fn limits() -> ImageLimits {
    ImageLimits::new().with_mips(false).with_gpu_only(true).with_first_frame_only(true)
}

fn trace() -> bool {
    static T: OnceLock<bool> = OnceLock::new();
    *T.get_or_init(|| std::env::var_os("KIT_IMAGE_TRACE").is_some())
}

/// Wakes [`settle`] after `delay`, unless a timer is already pending: [`settle`] arms the next one
/// while a box is still moving, so one pending timer serves every picture.
fn arm(delay: Duration) {
    if TIMER.swap(true, Ordering::AcqRel) {
        return;
    }
    let n = TIMERS.fetch_add(1, Ordering::Relaxed) + 1;
    if trace() {
        eprintln!("kit: image timer {n} at {:.1}", crate::now_ms());
    }
    std::thread::spawn(move || {
        std::thread::sleep(delay);
        TIMER.store(false, Ordering::Release);
        wake();
    });
}

/// Moves whenever a picture settles or is asked for again (the view's memo keys mix it in).
pub fn revision() -> u64 {
    REVISION.load(Ordering::Relaxed)
}

/// What the inspect interface shows of each image element, by its key: its state and its fit.
fn published() -> &'static Mutex<HashMap<String, (&'static str, &'static str)>> {
    static P: OnceLock<Mutex<HashMap<String, (&'static str, &'static str)>>> = OnceLock::new();
    P.get_or_init(Default::default)
}

/// The state (`loading`, `shown`, `failed`) and the fit of the image element with this key.
pub fn inspect(key: &str) -> Option<(&'static str, &'static str)> {
    published().lock().unwrap().get(key).copied()
}

/** Whether any image element's picture is still loading: the inspect interface's `idle` waits
 *  for none (a decode runs off the frame's path, so the renderer alone would call it idle). */
pub fn loading() -> bool {
    published().lock().unwrap().values().any(|(s, _)| *s == "loading")
}

fn fit_name(f: Fit) -> &'static str {
    match f {
        Fit::Contain => "contain",
        Fit::Cover => "cover",
        Fit::Fill => "fill",
        Fit::None => "none",
    }
}

fn renderer_fit(f: Fit) -> SurfaceFit {
    match f {
        Fit::Contain | Fit::None => SurfaceFit::Fit,
        Fit::Cover => SurfaceFit::Fill,
        Fit::Fill => SurfaceFit::Stretch,
    }
}

fn renderer_align(p: Place) -> Align {
    match p {
        Place::Start => Align::Start,
        Place::Center => Align::Center,
        Place::End => Align::End,
    }
}

/// Any thread: a picture settled, or a box has been still long enough. Runs [`settle`] on the
/// view's thread.
fn wake() {
    if let Some(h) = HANDLE.get() {
        h.redraw_changed(settle);
    }
}

/// The renderer's handle on pixels decoded elsewhere, made at their first draw and kept with them in
/// the core, so that the renderer uploads them once. It shares their memory.
fn pixels(p: &ki::Pixels) -> Pixels {
    let made = p.drawn.get_or_init(|| Box::new(Pixels::from_shared(p.size[0], p.size[1], p.rgba.clone())));
    made.downcast_ref::<Pixels>().cloned().unwrap_or_default()
}

/// The element of image node `id`. `radius`: its corner radius, which clips a picture drawn at
/// its own size (a fitted picture is clipped by the renderer).
pub fn element(id: NodeId, key: &str, spec: Option<&ki::Image>, listens: u32, row: bool, radius: f32) -> El {
    let mut e = if row { rune::row() } else { rune::col() };
    let Some(spec) = spec else { return e };
    let decoded = if let Source::Pixels(n) = &spec.source { Some(n.pixels.clone().or_else(|| ki::pixels(n.id))) } else { None };
    // A template row's node has no state to tell and no event: the row's record says whether it has
    // a picture.
    if let Some(found) = &decoded
        && crate::template::is_row(id)
    {
        let Some(p) = found else { return e };
        let [h, v] = [renderer_align(spec.align.horizontal), renderer_align(spec.align.vertical)];
        return e.pixels_fit(&pixels(p), renderer_fit(spec.fit)).surface_anchor(h, v);
    }
    let mut told = false;
    let drawn = ENTRIES.with(|m| {
        let mut m = m.borrow_mut();
        let is_new = !m.contains_key(&id);
        let entry = m.entry(id).or_insert_with(|| Entry {
            spec: spec.clone(),
            key: key.to_string(),
            listens,
            laid: BOXES.with(|b| b.borrow().get(key).copied()),
            is_early: false,
            moved: None,
            held: None,
            picture: None,
            drawn: None,
            uploading: None,
            state: State::Loading,
            reported: false,
            asked: 0,
            classifying: false,
        });
        entry.listens = listens;
        entry.key = key.to_string();
        let is_other = is_new || entry.spec.source != spec.source || entry.spec.fit != spec.fit;
        // Before the request below, which reads it: a box that keeps its size is not laid out
        // again, so nothing would ask for the new picture later.
        entry.spec = spec.clone();
        if is_other {
            // Another picture, or decoded otherwise. What is drawn stays.
            entry.held = None;
            entry.picture = None;
            entry.uploading = None;
            entry.state = State::Loading;
            entry.reported = false;
            if entry.laid.is_some() && decoded.is_none() {
                request(entry);
                entry.is_early = true;
            }
        }
        if let Some(found) = &decoded {
            // Known at once; its event goes out after this build (`settle`).
            if entry.state == State::Loading {
                entry.state = match found {
                    Some(p) => State::Shown { width: p.size[0], height: p.size[1] },
                    None => State::Failed { kind: FailKind::NotFound, detail: "its pixels were released before it was given them".into() },
                };
                told = true;
            }
            entry.drawn = found.as_ref().map(|p| Drawn::Pixels(pixels(p), p.size));
        } else {
            take_up(entry);
        }
        publish(entry);
        entry.drawn.as_ref().map(|d| (d.parts(), entry.laid))
    });
    if told {
        wake();
    }
    // The box is heard of to decode for it, or to place a picture at its own size in it: pixels given
    // whole need neither when they are fitted. And to ask costs a frame: the renderer draws one more
    // to deliver a layout report, with the same pixels (T1506).
    if decoded.is_none() || spec.fit == Fit::None {
        e = e.on_layout_any(move |r: [f32; 4], tx: &mut Tx| laid_out(id, [r[2], r[3]], tx.scale()));
    }
    let Some(((pixels, intrinsic), laid)) = drawn else { return e };
    let [h, v] = [renderer_align(spec.align.horizontal), renderer_align(spec.align.vertical)];
    if spec.fit == Fit::None {
        // At its own size, a pixel a point, placed by `align` in the box and clipped by it.
        if let (Some([iw, ih]), Some(([w, bh], _))) = (intrinsic, laid) {
            let [sx, sy] = spec.align.shares();
            e = e.clip_rounded(radius).child(el().size(iw, ih).pixels(&pixels).absolute((w - iw) * sx, (bh - ih) * sy));
        }
        return e;
    }
    e.pixels_fit(&pixels, renderer_fit(spec.fit)).surface_anchor(h, v)
}

/// An image element's style. A picture covers what its element paints, so a border goes over the
/// picture, along its edge, in an element of its own that takes no room and no input.
pub fn paint(e: El, st: &Style, dark: bool) -> El {
    if st.bw.is_none() && st.bws.is_none() {
        return crate::paint::apply(e, st, dark);
    }
    let edge = Style {
        bw: st.bw,
        bws: st.bws,
        bc: st.bc,
        bstyle: st.bstyle,
        radius: st.radius,
        corners: st.corners,
        curve: st.curve,
        corner_smoothing: st.corner_smoothing,
        ..Style::default()
    };
    // A ring beside a border draws nothing (`paint::apply_border`); it must not take its place.
    let under = Style { bw: None, bws: None, ring: None, ..st.clone() };
    let over = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).motion(rune::Spring::NONE).inert();
    crate::paint::apply(e, &under, dark).child(crate::paint::apply_border(over, &edge, dark, false))
}

/// The box of image node `id` was laid out: decode for it now if nothing is held or what is held was
/// asked for before this layout, or once it has been still for [`ki::RESIZE_SETTLE_MS`] if it has
/// moved past what is held.
fn laid_out(id: NodeId, size: [f32; 2], scale: f32) {
    ENTRIES.with(|m| {
        let mut m = m.borrow_mut();
        let Some(entry) = m.get_mut(&id) else { return };
        BOXES.with(|b| b.borrow_mut().insert(entry.key.clone(), (size, scale)));
        let is_early = std::mem::take(&mut entry.is_early);
        if entry.laid == Some((size, scale)) {
            return;
        }
        entry.laid = Some((size, scale));
        if matches!(entry.spec.source, Source::Pixels(_)) {
            // At its own size it is placed from the box, which the next build knows.
            if entry.spec.fit == Fit::None {
                REVISION.fetch_add(1, Ordering::Relaxed);
                wake();
            }
            return;
        }
        let is_outgrown = entry.spec.fit != Fit::None && ki::target(size, scale, entry.held).is_some();
        if (entry.held.is_none() && entry.picture.is_none()) || (is_early && is_outgrown) {
            request(entry);
        } else if is_outgrown {
            entry.moved = Some(Instant::now());
            arm(Duration::from_millis(ki::RESIZE_SETTLE_MS + 10));
        }
    });
}

/// The picture asked for takes the place of what the element draws, if the next frame can draw it.
fn take_up(entry: &mut Entry) -> bool {
    let Some(p) = entry.picture.as_ref().filter(|p| p.is_ready() && p.error().is_none()) else { return false };
    if matches!(&entry.drawn, Some(Drawn::Picture(d)) if d.id() == p.id()) {
        return true;
    }
    if !can_be_drawn(p, &entry.key, &mut entry.uploading) {
        return false;
    }
    entry.uploading = None;
    entry.drawn = Some(Drawn::Picture(p.clone()));
    true
}

/// Whether the next frame draws a decoded picture. A large one has to be on the GPU first: it is asked
/// for there, `uploading` from then on, and past [`UPLOAD_LIMIT`] it is not waited for any more.
fn can_be_drawn(p: &Picture, key: &str, uploading: &mut Option<Instant>) -> bool {
    let is_apart = p.size().is_some_and(|[w, h]| w.max(h) > APART);
    if !is_apart || !crate::window::is_on_gpu() || (p.is_resident() && !never_up()) {
        return true;
    }
    // Asked again while it is on its way, this does nothing; it matters when the GPU was not ready
    // for the first, or has lost the picture since.
    p.warm();
    let since = *uploading.get_or_insert_with(|| {
        if trace() {
            eprintln!("kit: image upload {key} {:?} at {:.1}", p.size().unwrap_or_default(), crate::now_ms());
        }
        Instant::now()
    });
    let is_late = since.elapsed() >= UPLOAD_LIMIT;
    if is_late {
        eprintln!("kit: image {key}: not on the GPU {} ms after it was decoded, and not waited for any more", UPLOAD_LIMIT.as_millis());
    }
    is_late
}

/// In the behaviour checks' build only: with KIT_TEST_UPLOADS_NEVER_END, no picture is ever seen to
/// have come to the GPU.
#[cfg(feature = "test-hooks")]
fn never_up() -> bool {
    std::env::var_os("KIT_TEST_UPLOADS_NEVER_END").is_some()
}
#[cfg(not(feature = "test-hooks"))]
fn never_up() -> bool {
    false
}

/// Asks the renderer for the entry's picture at its laid-out box.
fn request(entry: &mut Entry) {
    let Some((size, scale)) = entry.laid else { return };
    // A picture at its own size is decoded whole; a fitted one at the box's pixels.
    let target = if entry.spec.fit == Fit::None { Some([0, 0]) } else { ki::target(size, scale, None) };
    let Some(target) = target else { return };
    let limits = limits();
    let fit = renderer_fit(entry.spec.fit);
    let picture = CACHE.with(|c| match (&entry.spec.source, entry.spec.fit) {
        (Source::Path(p), Fit::None) => Some(c.file_with_limits(p, size[0].max(size[1]), scale, limits)),
        (Source::Path(p), _) => Some(c.file_resized_with_limits(p, size, scale, fit, limits)),
        (Source::Bytes(n), Fit::None) => ki::bytes(*n).map(|b| c.load_with_limits(b, limits)),
        (Source::Bytes(n), _) => ki::bytes(*n).map(|b| c.load_resized_with_limits(b, size, scale, fit, limits)),
        (Source::Pixels(_), _) => None,
    });
    entry.held = Some(target);
    entry.uploading = None;
    entry.moved = None;
    entry.reported = false;
    entry.asked += 1;
    entry.classifying = false;
    if trace() {
        eprintln!("kit: image request {} {} held {:?} at {:.1}", entry.key, entry.asked, target, crate::now_ms());
    }
    match picture {
        Some(p) => {
            // One that another element shows is ready now, and its cache wakes nobody for it.
            if p.is_ready() || p.error().is_some() {
                wake();
            }
            entry.state = State::Loading;
            entry.picture = Some(p);
        }
        None => {
            // Bytes are put before the batch that names them and dropped only after the batch in
            // which no element uses them: missing bytes mean this element's source has already
            // been replaced by a batch still to come, which resets the entry. Not a failure.
            entry.state = State::Loading;
            entry.picture = None;
        }
    }
    publish(entry);
    REVISION.fetch_add(1, Ordering::Relaxed);
}

fn publish(entry: &Entry) {
    if !entry.key.is_empty() {
        published().lock().unwrap().insert(entry.key.clone(), (entry.state.name(), fit_name(entry.spec.fit)));
    }
}

fn is_alive(h: &Host, id: NodeId) -> bool {
    h.tree().nodes.get(&id).is_some_and(|n| n.kind == kit_core::protocol::Kind::Image)
}

/// After each view build: forgets the entries of image nodes that are gone, so their pictures'
/// handles drop at once and the renderer's decoder skips or stops a decode nobody wants (it holds
/// a picture weakly), instead of finishing it during the next entry's first frames (T252,
/// canvas.switch). What is kept by key goes with the last element that has the key: a new node may
/// have taken it in this build. Nothing else forgets an entry, or a node about to be built would
/// not find the box of the one it replaces.
pub fn prune(h: &Host) {
    ENTRIES.with(|m| {
        let mut m = m.borrow_mut();
        let had = m.len();
        m.retain(|&id, e| {
            let alive = is_alive(h, id);
            if !alive && trace() {
                eprintln!("kit: image gone {} at {:.1}", e.key, crate::now_ms());
            }
            alive
        });
        if m.len() == had {
            return;
        }
        let keys: HashSet<&str> = m.values().map(|e| e.key.as_str()).collect();
        published().lock().unwrap().retain(|k, _| keys.contains(k.as_str()));
        BOXES.with(|b| b.borrow_mut().retain(|k, _| keys.contains(k.as_str())));
    });
}

/// The view's thread: settles what the renderer has finished (each element's state, its event)
/// and asks again for boxes that have been still long enough. A node that has left is passed over;
/// [`prune`] forgets it.
/// The elements to draw again.
pub fn settle(h: &Host) -> Vec<NodeId> {
    let mut changed = Vec::new();
    ENTRIES.with(|m| {
        let mut m = m.borrow_mut();
        for (id, asked, kind) in std::mem::take(&mut *CLASSIFIED.lock().unwrap()) {
            let Some(e) = m.get_mut(&id).filter(|e| is_alive(h, id) && e.asked == asked && e.classifying) else { continue };
            e.classifying = false;
            e.drawn = None;
            let detail = e.picture.as_ref().and_then(|p| p.error()).map(|err| err.to_string()).unwrap_or_default();
            e.state = State::Failed { kind, detail };
            report(id, e);
            publish(e);
            changed.push(id);
        }
        let settle_after = Duration::from_millis(ki::RESIZE_SETTLE_MS);
        let mut next: Option<Duration> = None;
        for (&id, e) in m.iter_mut().filter(|(id, _)| is_alive(h, **id)) {
            if let (Some(at), Some((size, scale))) = (e.moved, e.laid) {
                if at.elapsed() >= settle_after {
                    if ki::target(size, scale, e.held).is_some() {
                        request(e);
                        changed.push(id);
                    }
                    e.moved = None;
                } else {
                    let left = settle_after - at.elapsed() + Duration::from_millis(10);
                    next = Some(next.map_or(left, |n| n.min(left)));
                }
            }
            let Some(p) = &e.picture else {
                if !e.reported {
                    report(id, e);
                }
                continue;
            };
            if e.reported || e.classifying || !(p.is_ready() || p.error().is_some()) {
                continue;
            }
            if p.error().is_some() {
                // Its kind is found out from the source, off this thread; reported when known.
                e.classifying = true;
                let bytes = match &e.spec.source {
                    Source::Bytes(n) => ki::bytes(*n),
                    Source::Path(_) | Source::Pixels(_) => None,
                };
                let (source, missing, asked) = (e.spec.source.clone(), p.is_not_found(), e.asked);
                std::thread::spawn(move || {
                    let kind = classify(&source, missing, bytes.as_deref());
                    CLASSIFIED.lock().unwrap().push((id, asked, kind));
                    wake();
                });
                continue;
            }
            let [w, h] = p.intrinsic_size().unwrap_or([0.0, 0.0]);
            if !take_up(e) {
                next = Some(next.map_or(UPLOAD_LOOK, |n| n.min(UPLOAD_LOOK)));
                continue;
            }
            e.state = State::Shown { width: w.round() as u32, height: h.round() as u32 };
            report(id, e);
            publish(e);
            changed.push(id);
        }
        if let Some(delay) = next {
            arm(delay);
        }
    });
    if !changed.is_empty() {
        REVISION.fetch_add(1, Ordering::Relaxed);
    }
    changed
}

/// The longest start of a file read to find out why it failed: enough for any header we probe.
const HEAD: usize = 1 << 20;
/// The renderer reads no source longer than this (its own limit, 256 MiB).
const MAX_SOURCE: u64 = 256 << 20;

/// What kind of failure a source that failed to decode is, from the source itself: whether the
/// renderer found the file missing (the one fact its error carries), whether we can open and read
/// it, and its header as the renderer's own probe reads it, under the decode's limits and under
/// none, with the first bytes' signature where no header is recognized (`kit_core::image::
/// fail_kind`). Never from the error's text. Runs on a thread of its own.
fn classify(source: &Source, missing: bool, bytes: Option<&[u8]>) -> FailKind {
    use rune::image::{RasterFormat as F, probe_raster, probe_raster_with_format};
    if missing {
        return ki::fail_kind(Found::Missing);
    }
    let head: Vec<u8> = match (source, bytes) {
        (_, Some(b)) => b[..b.len().min(HEAD)].to_vec(),
        (Source::Path(p), None) => match read_head(p) {
            Ok(h) => h,
            Err(found) => return ki::fail_kind(found),
        },
        (Source::Bytes(_) | Source::Pixels(_), None) => Vec::new(),
    };
    let unbounded = ImageLimits::new().with_max_source_side(u32::MAX).with_max_source_pixels(u64::MAX).with_max_source_alloc(u64::MAX);
    let format = probe_raster_with_format(&head, unbounded)
        .ok()
        .map(|(_, f)| matches!(f, F::Png | F::Jpeg | F::Gif | F::Webp | F::Bmp | F::Ico));
    let within = probe_raster(&head, limits()).is_ok();
    ki::fail_kind(Found::Header { format, within, signature: ki::decoded_signature(&head) })
}

/// The start of the file at `path`, or what stopped us reading it.
fn read_head(path: &str) -> Result<Vec<u8>, Found> {
    use std::io::Read;
    let meta = std::fs::metadata(path).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { Found::Missing } else { Found::Unreadable })?;
    if !meta.is_file() {
        return Err(Found::Unreadable);
    }
    if meta.len() > MAX_SOURCE {
        return Err(Found::TooLong);
    }
    let mut head = Vec::new();
    std::fs::File::open(path).and_then(|f| f.take(HEAD as u64).read_to_end(&mut head)).map_err(|_| Found::Unreadable)?;
    Ok(head)
}

fn report(id: NodeId, e: &mut Entry) {
    e.reported = true;
    // KIT_IMAGE_TRACE: one line per settled picture, with the renderer's picture it drew from (two
    // elements of one source at one size share one: test/images.py).
    if trace() {
        let pic = e.picture.as_ref().map(|p| format!("{:?}", p.id())).unwrap_or_default();
        eprintln!("kit: image trace {} {} picture {pic} held {:?} at {:.1}", e.key, e.state.name(), e.held, crate::now_ms());
    }
    match &e.state {
        State::Shown { width, height } if e.listens & listen::LOAD != 0 => {
            crate::emit(Event::Load { id, width: *width, height: *height })
        }
        State::Failed { kind, detail } => {
            eprintln!("kit: image {id}: {}: {detail}", kind.name());
            if e.listens & listen::LOAD_FAILED != 0 {
                crate::emit(Event::LoadFailed { id, kind: *kind, detail: detail.clone() })
            }
        }
        _ => {}
    }
}
