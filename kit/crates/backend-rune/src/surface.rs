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
//! - Linux: the renderer imports the dmabuf on its Vulkan device and copies it into a pool of
//!   its own (Rune's contract for dmabufs).
//! - Anywhere: pixels in memory are uploaded.
//!
//! Resizing: the element draws the frame at one texel per device pixel from its top-left
//! corner, never scaled. While the producer catches up with a new size, a frame smaller than
//! the element leaves the element's background showing at the right and bottom, and a larger
//! one is cropped: the page never stretches and then jumps.
//!
//! The renderer tells an element its box under the element's key (its test id, in its place), and
//! again only when the box moves. A surface that takes the key and the box of another, as an
//! element's new source or as a new element, is told nothing, so the box last told is kept by key
//! ([`TOLD`]) and handed on (T688; pictures have the same, image.rs).

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use kit_core::NodeId;
use kit_core::protocol::Kind;
use kit_core::surface::{self as ks, Alpha, Frame, FrameHandle, Input, Layer, SurfaceClient, SurfaceHost, SurfaceSize};
use rune::native_surface::{ByteFrame, ColorInfo, Format};
use rune::{Align, El, NativeSurface, SurfaceFit, Tx, el};

use crate::HANDLE;
use crate::view::Host;

#[derive(Default)]
struct State {
    client: Option<Arc<dyn SurfaceClient>>,
    popup: Option<[f32; 4]>,
    cursor: ks::Cursor,
    caret: Option<[f32; 4]>,
    size: Option<SurfaceSize>,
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
    pub to_complete_ms: Vec<f64>,
    /// Time spent inside `present` (the copy, when copying), milliseconds.
    pub present_ms: Vec<f64>,
}

/// The box the renderer last told under a surface element's key.
struct Told {
    /// The element that has the key.
    node: NodeId,
    /// The surface it draws.
    surface: Weak<RuneSurface>,
    size: SurfaceSize,
}

thread_local! {
    /// By the element's key, on the thread that builds the view.
    static TOLD: RefCell<HashMap<String, Told>> = RefCell::default();
}

pub struct RuneSurface {
    main: NativeSurface,
    popup: NativeSurface,
    state: Mutex<State>,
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
            let s = RuneSurface { main: NativeSurface::new(), popup: NativeSurface::new(), state: Mutex::default() };
            // A browser engine's output, like any compositor's, is premultiplied.
            s.main.set_premultiplied(true);
            s.popup.set_premultiplied(true);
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

pub fn remove(name: &str) {
    registry().lock().unwrap().remove(name);
}

static REVISION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Moves whenever a surface's popup, cursor or caret changes (the view's memo keys mix it in).
pub fn revision() -> u64 {
    REVISION.load(std::sync::atomic::Ordering::Relaxed)
}

/// Re-runs the view: the popup, the cursor or the caret changed, which are element properties.
fn rebuild() {
    REVISION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if let Some(h) = HANDLE.get() {
        h.update_if(|_h: &mut Host, _tx: &mut Tx| true);
    }
}

impl RuneSurface {
    fn client(&self) -> Option<Arc<dyn SurfaceClient>> {
        self.state.lock().unwrap().client.clone()
    }

    fn send(&self, input: Input) {
        if let Some(c) = self.client() {
            c.input(input)
        }
    }

    /// Hands input to the producer as if it came from the element (tests and measurement
    /// tools: the same path as real input from this point on). Any thread.
    pub fn inject(&self, input: Input) {
        self.send(input)
    }

    /// Reports a size to the producer as if layout had given it (measurement tools, when the
    /// window is not drawing: a locked screen draws nothing, so layout does not run).
    pub fn inject_layout(&self, width: f32, height: f32, scale: f32) {
        self.laid_out(SurfaceSize { width, height, scale })
    }

    fn laid_out(&self, size: SurfaceSize) {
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
    fn present(&self, layer: Layer, frame: Frame<'_>) {
        let target = match layer {
            Layer::Main => &self.main,
            Layer::Popup => &self.popup,
        };
        target.set_premultiplied(frame.alpha == Alpha::Premultiplied);
        let t0 = std::time::Instant::now();
        let id = {
            let mut st = self.state.lock().unwrap();
            st.frames += 1;
            let id = st.frames;
            if layer == Layer::Main {
                st.arrived.push_back((id, t0));
                if st.arrived.len() > 64 {
                    st.arrived.pop_front();
                }
            }
            id
        };
        let r = match frame.handle {
            #[cfg(target_os = "macos")]
            FrameHandle::IoSurface(ptr) => macos::push(target, ptr, id),
            FrameHandle::Bgra { data, stride } => push_bytes(target, data, stride, frame.width, frame.height, id),
            #[cfg(target_os = "linux")]
            FrameHandle::Dmabuf { fourcc, modifier, planes } => linux::push(target, fourcc, modifier, planes, frame.width, frame.height, id),
            #[allow(unreachable_patterns)]
            _ => Err("this platform cannot show that kind of frame".to_string()),
        };
        if let Err(e) = r {
            eprintln!("kit: surface frame: {e}");
        }
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        push_capped(&mut self.state.lock().unwrap().stats.present_ms, ms);
    }

    fn popup(&self, rect: Option<[f32; 4]>) {
        let changed = {
            let mut st = self.state.lock().unwrap();
            std::mem::replace(&mut st.popup, rect) != rect
        };
        if rect.is_none() {
            self.popup.clear();
        }
        if changed {
            rebuild()
        }
    }

    fn cursor(&self, cursor: ks::Cursor) {
        let changed = std::mem::replace(&mut self.state.lock().unwrap().cursor, cursor) != cursor;
        if changed {
            rebuild()
        }
    }

    fn focus_next(&self, forward: bool) {
        if let Some(h) = HANDLE.get() {
            h.update_if(move |_h: &mut Host, tx: &mut Tx| {
                if forward { tx.focus_next_in("kit-root", true) } else { tx.focus_previous_in("kit-root", true) }
                false
            });
        }
    }

    fn caret(&self, rect: Option<[f32; 4]>) {
        let changed = std::mem::replace(&mut self.state.lock().unwrap().caret, rect) != rect;
        if changed {
            rebuild()
        }
    }

    fn attach(&self, client: Option<Arc<dyn SurfaceClient>>) {
        let size = {
            let mut st = self.state.lock().unwrap();
            st.client = client.clone();
            st.size
        };
        if let (Some(c), Some(s)) = (client, size) {
            c.resized(s)
        }
    }

    fn size(&self) -> Option<SurfaceSize> {
        self.state.lock().unwrap().size
    }
}

fn push_capped(v: &mut Vec<f64>, x: f64) {
    if v.len() >= 4096 {
        v.remove(0);
    }
    v.push(x)
}

fn push_bytes(target: &NativeSurface, data: &[u8], stride: u32, w: u32, h: u32, id: u64) -> Result<(), String> {
    let row = w as usize * 4;
    let mut packed = Vec::with_capacity(row * h as usize);
    for y in 0..h as usize {
        let start = y * stride as usize;
        packed.extend_from_slice(data.get(start..start + row).ok_or("frame shorter than its size")?);
    }
    target.push_bytes(ByteFrame { width: w, height: h, format: Format::Bgra, color: ColorInfo::default(), planes: [packed, Vec::new()] }, id)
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

    pub(super) fn push(target: &NativeSurface, ptr: *mut c_void, id: u64) -> Result<(), String> {
        if ptr.is_null() {
            return Err("null IOSurface".into());
        }
        if copy_mode() {
            return copy::push(target, ptr, id);
        }
        // A buffer we still hold an earlier frame on: the producer did not wait for us (Chromium's
        // pool does not always honour the use count). Its new content is complete, so this frame
        // is copied, and the surface is not held again.
        // SAFETY: a live IOSurfaceRef lent for this call.
        if unsafe { IOSurfaceIsInUse(ptr) } {
            super::REUSED_IN_USE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return copy::push(target, ptr, id);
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
        let pb = PixelBuffer::from_io_surface(surface, ColorInfo::default())?.on_release(move || drop(held));
        target.push(pb, id)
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

        pub(super) fn push(target: &NativeSurface, src: *mut c_void, id: u64) -> Result<(), String> {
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
            target.push(pb, id)
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    pub(super) fn push(_t: &NativeSurface, _fourcc: u32, _modifier: u64, _planes: &[ks::DmabufPlane], _w: u32, _h: u32, _id: u64) -> Result<(), String> {
        // Not wired yet: see docs/web-view.md, "Linux".
        Err("dmabuf frames are not wired on Linux yet".into())
    }
}

pub(crate) fn cursor(c: ks::Cursor) -> rune::Cursor {
    use ks::Cursor as C;
    use rune::Cursor as R;
    match c {
        C::Default | C::ContextMenu | C::VerticalText => R::Default,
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

fn mods(m: rune::Mods) -> ks::Mods {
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

/// Tells `s` the box it was given with the element's key `key`, once the view being built is laid
/// out: its producer is not called from inside a build, and a box that this layout changes is told
/// only as it ends up.
fn hand_on(key: String, s: Weak<RuneSurface>) {
    let Some(h) = HANDLE.get() else { return };
    h.update_if(move |_h: &mut Host, _tx: &mut Tx| {
        let size = TOLD.with(|t| t.borrow().get(&key).filter(|t| t.surface.ptr_eq(&s)).map(|t| t.size));
        if let (Some(s), Some(size)) = (s.upgrade(), size) {
            s.laid_out(size)
        }
        false
    });
}

/// After each view build: forgets the boxes of the keys that no surface element has any more, as
/// the renderer does. A new element may have taken a key in this build.
pub fn prune(h: &Host) {
    TOLD.with(|t| t.borrow_mut().retain(|key, t| h.tree.nodes.get(&t.node).is_some_and(|n| n.kind == Kind::Surface && n.key == *key)));
}

/// The element for the `surface` node `id`, whose key is `node_key`: the main picture, the popup
/// above it, and input to the producer. Called from the view; `e`'s styles are applied by the caller.
pub fn element(id: NodeId, node_key: &str, source: &str) -> El {
    let s = get(source);
    let is_handed_on = TOLD.with(|t| {
        t.borrow_mut().get_mut(node_key).is_some_and(|t| {
            t.node = id;
            let before = std::mem::replace(&mut t.surface, Arc::downgrade(&s));
            !before.ptr_eq(&t.surface)
        })
    });
    if is_handed_on {
        hand_on(node_key.to_string(), Arc::downgrade(&s));
    }
    let st = s.state.lock().unwrap();
    let (popup, cur, caret) = (st.popup, st.cursor, st.caret);
    drop(st);
    let mut e = el()
        .native_surface(&s.main, SurfaceFit::Fill)
        .surface_unscaled(true)
        .surface_anchor(Align::Start, Align::Start)
        .focusable(true)
        .cursor(cursor(cur))
        .pointer_buttons([rune::PointerButton::Secondary]);
    let (s1, node_key) = (s.clone(), node_key.to_string());
    e = e.on_layout_any(move |r: [f32; 4], tx: &mut Tx| {
        let size = SurfaceSize { width: r[2], height: r[3], scale: tx.scale() };
        TOLD.with(|t| t.borrow_mut().insert(node_key.clone(), Told { node: id, surface: Arc::downgrade(&s1), size }));
        s1.laid_out(size)
    });
    let s2 = s.clone();
    e = e.on_pointer_move_any(move |p: rune::PointerEvent, tx: &mut Tx| {
        if !p.pressing {
            s2.send(Input::PointerMove { x: p.x, y: p.y, mods: mods(tx.mods()) });
        }
        tx.live_only();
    });
    let s3 = s.clone();
    e = e.on_hover_change_any(move |on: bool, tx: &mut Tx| {
        if !on {
            s3.send(Input::PointerLeave)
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
        match d.phase {
            rune::Phase::Down => s4.send(Input::Button { x, y, button, down: true, clicks: d.clicks.max(1), mods: m }),
            rune::Phase::Move => s4.send(Input::PointerMove { x, y, mods: m }),
            rune::Phase::Up => s4.send(Input::Button { x, y, button, down: false, clicks: d.clicks.max(1), mods: m }),
        }
        tx.live_only();
    });
    let s5 = s.clone();
    e = e.on_wheel_any(move |w: rune::WheelEvent, tx: &mut Tx| {
        let phase = if w.momentum {
            ks::WheelPhase::Momentum
        } else {
            match w.phase {
                rune::GesturePhase::Began => ks::WheelPhase::Began,
                rune::GesturePhase::Ended => ks::WheelPhase::Ended,
                _ => ks::WheelPhase::Moved,
            }
        };
        s5.send(Input::Wheel { x: w.x, y: w.y, dx: w.dx, dy: w.dy, precise: w.precise, phase, mods: mods(w.mods) });
        tx.live_only();
        true
    });
    let s6 = s.clone();
    e = e.on_key_any(move |k: &rune::KeyEvent, tx: &mut Tx| {
        let Some((key, text)) = key(k) else { return false };
        // Tab and Shift-Tab go to the page too; it hands focus back when it runs out of stops.
        s6.send(Input::Key { key, down: true, repeat: tx.key_repeat(), mods: mods(k.mods), native: 0, text });
        tx.live_only();
        true
    });
    let s7 = s.clone();
    e = e.on_key_up(move |_h: &mut Host, k: &rune::KeyEvent, tx: &mut Tx| {
        let Some((key, _)) = key(k) else { return false };
        s7.send(Input::Key { key, down: false, repeat: false, mods: mods(k.mods), native: 0, text: None });
        tx.live_only();
        true
    });
    let s8 = s.clone();
    e = e.on_focus_change_any(move |on: bool, _tx: &mut Tx| s8.send(Input::Focus { on }));
    if let Some([x, y, w, h]) = popup {
        e = e.child(
            el().absolute(x, y)
                .w(w)
                .h(h)
                .native_surface(&s.popup, SurfaceFit::Fill)
                .surface_unscaled(true)
                .surface_anchor(Align::Start, Align::Start),
        );
    }
    if let Some([x, y, w, h]) = caret {
        e = e.child(el().absolute(x, y).w(w.max(1.0)).h(h).ime_cursor());
    }
    e
}
