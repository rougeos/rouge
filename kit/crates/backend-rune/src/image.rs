//! Image elements (`kit_core::image`, `docs/images.md`), drawn with the renderer's picture
//! library: it reads and decodes on its own decoder threads, never in a view or a frame, and
//! decodes straight to the size asked for. The size asked for is the element's laid-out box at
//! the display's scale ([`kit_core::image::target`]), so a 5K wallpaper on a 1440p display is
//! held at 1440p. A picture's copy in memory is dropped once it is on the GPU (it is decoded
//! again from its source if the GPU loses it), and no smaller levels are built: a picture is
//! drawn at the size it was decoded for, or decoded again.
//!
//! Until a picture is ready, and when it fails, the element draws its style alone. When the
//! renderer has settled one, it calls the cache's waker; the view runs again ([`revision`]) and
//! the element's `load` or `loadfailed` event goes out.
//!
//! The pictures, their cache and the elements' entries live on the thread that builds the view.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use kit_core::NodeId;
use kit_core::image::{self as ki, Fit, Place, Source, State};
use kit_core::protocol::{Event, listen};
use rune::image::{Image as Picture, ImageCache, ImageLimits};
use rune::{Align, El, SurfaceFit, Tx, el};

use crate::HANDLE;
use crate::view::Host;

struct Entry {
    spec: ki::Image,
    key: String,
    listens: u32,
    /// The box as last laid out, in points, and the display's scale.
    laid: Option<([f32; 2], f32)>,
    /// When the box last took a size other than the one held.
    moved: Option<Instant>,
    /// The size asked for, in device pixels, and the picture.
    held: Option<[u32; 2]>,
    picture: Option<Picture>,
    state: State,
    reported: bool,
}

thread_local! {
    static ENTRIES: RefCell<HashMap<NodeId, Entry>> = RefCell::default();
    static CACHE: ImageCache = ImageCache::new(Arc::new(wake));
}

static REVISION: AtomicU64 = AtomicU64::new(0);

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
        h.update_if(|h: &mut Host, _tx: &mut Tx| settle(h));
    }
}

/// The element of image node `id`. `radius`: its corner radius, which clips a picture drawn at
/// its own size (a fitted picture is clipped by the renderer).
pub fn element(id: NodeId, key: &str, spec: Option<&ki::Image>, listens: u32, row: bool, radius: f32) -> El {
    let mut e = if row { rune::row() } else { rune::col() };
    let Some(spec) = spec else { return e };
    let drawn = ENTRIES.with(|m| {
        let mut m = m.borrow_mut();
        let entry = m.entry(id).or_insert_with(|| Entry {
            spec: spec.clone(),
            key: key.to_string(),
            listens,
            laid: None,
            moved: None,
            held: None,
            picture: None,
            state: State::Loading,
            reported: false,
        });
        entry.listens = listens;
        entry.key = key.to_string();
        if entry.spec.source != spec.source || entry.spec.fit != spec.fit {
            // Another picture, or decoded otherwise: asked for again at the next layout.
            entry.held = None;
            entry.picture = None;
            entry.state = State::Loading;
            entry.reported = false;
            if entry.laid.is_some() {
                request(entry);
            }
        }
        entry.spec = spec.clone();
        publish(entry);
        let pic = entry.picture.as_ref().filter(|p| p.is_ready() && p.error().is_none());
        pic.map(|p| (p.pixels().clone(), p.intrinsic_size(), entry.laid))
    });
    e = e.on_layout_any(move |r: [f32; 4], tx: &mut Tx| laid_out(id, [r[2], r[3]], tx.scale()));
    let Some((pixels, intrinsic, laid)) = drawn else { return e };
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

/// The box of image node `id` was laid out: decode for it now if nothing is held, or once it has
/// been still for [`ki::RESIZE_SETTLE_MS`] if it has moved past what is held.
fn laid_out(id: NodeId, size: [f32; 2], scale: f32) {
    ENTRIES.with(|m| {
        let mut m = m.borrow_mut();
        let Some(entry) = m.get_mut(&id) else { return };
        if entry.laid == Some((size, scale)) {
            return;
        }
        entry.laid = Some((size, scale));
        if entry.held.is_none() && entry.picture.is_none() {
            request(entry);
        } else if entry.spec.fit != Fit::None && ki::target(size, scale, entry.held).is_some() {
            entry.moved = Some(Instant::now());
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_millis(ki::RESIZE_SETTLE_MS + 10));
                wake();
            });
        }
    });
}

/// Asks the renderer for the entry's picture at its laid-out box.
fn request(entry: &mut Entry) {
    let Some((size, scale)) = entry.laid else { return };
    // A picture at its own size is decoded whole; a fitted one at the box's pixels.
    let target = if entry.spec.fit == Fit::None { Some([0, 0]) } else { ki::target(size, scale, None) };
    let Some(target) = target else { return };
    let limits = ImageLimits::new().with_mips(false).with_gpu_only(true).with_first_frame_only(true);
    let fit = renderer_fit(entry.spec.fit);
    let picture = CACHE.with(|c| match (&entry.spec.source, entry.spec.fit) {
        (Source::Path(p), Fit::None) => Some(c.file_with_limits(p, size[0].max(size[1]), scale, limits)),
        (Source::Path(p), _) => Some(c.file_resized_with_limits(p, size, scale, fit, limits)),
        (Source::Bytes(n), Fit::None) => ki::bytes(*n).map(|b| c.load_with_limits(b, limits)),
        (Source::Bytes(n), _) => ki::bytes(*n).map(|b| c.load_resized_with_limits(b, size, scale, fit, limits)),
    });
    entry.held = Some(target);
    entry.moved = None;
    entry.reported = false;
    match picture {
        Some(p) => {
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

/// The view's thread: settles what the renderer has finished (each element's state, its event),
/// asks again for boxes that have been still long enough, and forgets nodes that are gone.
/// Whether the view should run again.
pub fn settle(h: &Host) -> bool {
    let mut changed = false;
    ENTRIES.with(|m| {
        let mut m = m.borrow_mut();
        m.retain(|id, e| {
            let alive = h.tree.nodes.get(id).is_some_and(|n| n.kind == kit_core::protocol::Kind::Image);
            if !alive {
                published().lock().unwrap().remove(&e.key);
            }
            alive
        });
        for (&id, e) in m.iter_mut() {
            if let (Some(at), Some((size, scale))) = (e.moved, e.laid)
                && at.elapsed() >= Duration::from_millis(ki::RESIZE_SETTLE_MS)
            {
                if ki::target(size, scale, e.held).is_some() {
                    request(e);
                    changed = true;
                }
                e.moved = None;
            }
            let Some(p) = &e.picture else {
                if !e.reported {
                    report(id, e);
                }
                continue;
            };
            if e.reported || !(p.is_ready() || p.error().is_some()) {
                continue;
            }
            e.state = match p.error() {
                Some(err) => State::Failed(err.to_string()),
                None => {
                    let [w, h] = p.intrinsic_size().unwrap_or([0.0, 0.0]);
                    State::Shown { width: w.round() as u32, height: h.round() as u32 }
                }
            };
            report(id, e);
            publish(e);
            changed = true;
        }
    });
    if changed {
        REVISION.fetch_add(1, Ordering::Relaxed);
    }
    changed
}

fn report(id: NodeId, e: &mut Entry) {
    e.reported = true;
    // KIT_IMAGE_TRACE: one line per settled picture, with the renderer's picture it drew from (two
    // elements of one source at one size share one: test/images.py).
    if std::env::var_os("KIT_IMAGE_TRACE").is_some() {
        let pic = e.picture.as_ref().map(|p| format!("{:?}", p.id())).unwrap_or_default();
        eprintln!("kit: image trace {} {} picture {pic} held {:?}", e.key, e.state.name(), e.held);
    }
    match &e.state {
        State::Shown { width, height } if e.listens & listen::LOAD != 0 => {
            crate::emit(Event::Load { id, width: *width, height: *height })
        }
        State::Failed(reason) => {
            eprintln!("kit: image {id}: {reason}");
            if e.listens & listen::LOAD_FAILED != 0 {
                crate::emit(Event::LoadFailed { id, reason: reason.clone() })
            }
        }
        _ => {}
    }
}
