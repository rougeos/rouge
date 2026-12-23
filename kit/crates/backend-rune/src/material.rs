//! The window's material on our compositor (Linux): the elements marked `is_window_material` are
//! told to the compositor through its `rouge_material_v1` (desktop/compositor/protocols/
//! rouge-material-v1.xml; the compositor's side is desktop/compositor/src/material.rs and
//! src/blur.rs), which then draws a blur of what is behind the window behind them. The only file
//! that names the protocol, as shape.rs is for the window's shape.
//!
//! Only for a window opened for our compositor's shape (shape.rs, `active`): the same compositor,
//! the same frameless window. After each drawn frame, [`frame_drawn`] tells the compositor the
//! marked elements' rectangles as drawn, when they changed (whole points from the window's
//! top-left; the compositor cuts them to the window's rounded outline), and reads its answer,
//! whether it draws the blur: that is the window's `translucent` state (`Host::translucent`), for
//! `translucent:` styles. A compositor that does not offer the protocol, or does not draw it,
//! leaves the state off, and the material's opaque form is painted.
//!
//! The objects are made on the window's own Wayland connection, for the window's own surface
//! (`rune::wayland_surface`), and made again for a new one. Their events go to a queue of ours,
//! which a thread of ours reads (`kit-material`): the compositor's answer can change while the
//! window draws nothing (its blur turned off or on), and the view is then run again at once.
//!
//! Nothing of ours lies under the material: while the window is translucent and has some, the
//! background the backend paints behind every window's content is left out ([`is_ground_left_out`],
//! view.rs). Under the material's tint it would hide the blur. So an app that marks only a part of
//! its window paints the rest itself, all of it: what is not material is declared opaque (below).
//!
//! What is opaque. Such a window opens with alpha (window.rs), so that its material's tint is
//! translucent over the blur; it still tells the compositor what is opaque, on its surface, with
//! the same commit as the rectangles, so that the compositor need not draw what is behind it:
//! - painted in the opaque form: the whole window, less its corners (the compositor's);
//! - translucent: the window less the material's rectangles, once they and the window's size
//!   are what they were at the frame before; while they change, nothing (the smaller when one
//!   must lag); and from the opaque form to the translucent one, nothing first, a frame before
//!   the translucent form is painted, so that no translucent pixel is ever declared opaque.
//! The renderer leaves the region to us (`rune::wayland_host_owns_opaque_region`, the fork's
//! patch `host-opaque-region`): it is told only when it changes. Something that may move the
//! material (a batch of the app's applied, a new size) clears it before that frame is drawn, so
//! that the clear goes with that frame's own commit (`layout_may_change`).

use std::cell::RefCell;
use std::collections::HashMap;

use kit_core::NodeId;
use kit_core::tree::Node;
use rune::{El, Live};

use crate::view::Host;

/// The protocol's bound: at most 16 rectangles a surface.
const RECTS_MAX: usize = 16;

thread_local! {
    /// The marked elements, with their rectangles as drawn (window points).
    static PARTS: RefCell<HashMap<NodeId, Live<[f32; 4]>>> = RefCell::new(HashMap::new());
    static TOO_MANY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The window's size as last built, in points.
    static SIZE: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0.0, 0.0)) };
}

/// The most rectangles the opaque region is made of; past it, nothing is declared opaque.
const OPAQUE_MAX: usize = 64;

/// A node as it is built: when it is marked, its drawn rectangle published.
pub(crate) fn element(e: El, n: &Node, id: NodeId) -> El {
    if !crate::shape::active() || !crate::shape::on_window_thread() {
        return e;
    }
    if !n.props.is_window_material {
        PARTS.with(|m| m.borrow_mut().remove(&id));
        return e;
    }
    let live = PARTS.with(|m| m.borrow_mut().entry(id).or_insert_with(|| Live::new([0.0; 4])).clone());
    e.drawn_rect_into(&live)
}

/// Whether the window's own background is left out of the frame being built: it is translucent,
/// and a part of it is its material. A part marked in this very frame counts from the next one,
/// which its rectangle, new to the compositor, asks for (`frame_drawn`).
pub(crate) fn is_ground_left_out(translucent: bool) -> bool {
    translucent && PARTS.with(|m| !m.borrow().is_empty())
}

/// After the window's tree is built: forget the nodes that left it.
pub(crate) fn after_build(h: &Host) {
    if !crate::shape::active() {
        return;
    }
    PARTS.with(|m| m.borrow_mut().retain(|id, _| h.tree.nodes.get(id).is_some_and(|n| n.props.is_window_material)));
    if let Some(env) = h.env.get()
        && SIZE.with(|c| c.replace((env.width, env.height))) != (env.width, env.height)
    {
        // A new size: the material may move in the frame being built.
        layout_may_change();
    }
}

/// What the app changed may move the material in the frame about to be drawn (a batch applied,
/// a new size): while it is translucent, the opaque region is cleared now, on the window's
/// thread before that frame is drawn, so that the clear goes with that frame's commit; it is
/// declared again once two frames agree (`frame_drawn`).
pub(crate) fn layout_may_change() {
    #[cfg(target_os = "linux")]
    if crate::shape::active() {
        wl::clear_opaque();
    }
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
/// The marked rectangles as last drawn, grown to whole points (what the opaque region leaves out).
fn covered() -> Vec<[i32; 4]> {
    PARTS.with(|m| {
        m.borrow()
            .values()
            .map(|l| l.get())
            .filter(|r| r[2] > 0.0 && r[3] > 0.0)
            .map(|r| {
                let (x0, y0, x1, y1) = (r[0].floor(), r[1].floor(), (r[0] + r[2]).ceil(), (r[1] + r[3]).ceil());
                [x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32]
            })
            .collect()
    })
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
/// What a window of `size` points is opaque in: all of it less its corners (squares of `radius`),
/// less `holes`; none past `OPAQUE_MAX` rectangles.
fn opaque(size: (f32, f32), radius: u32, holes: &[[i32; 4]]) -> Vec<[i32; 4]> {
    let (w, h) = (size.0.floor() as i32, size.1.floor() as i32);
    let r = radius as i32;
    if w <= 0 || h <= 0 {
        return Vec::new();
    }
    let mut out: Vec<[i32; 4]> = if r > 0 && w > 2 * r && h > 2 * r {
        vec![[r, 0, w - 2 * r, r], [0, r, w, h - 2 * r], [r, h - r, w - 2 * r, r]]
    } else if r > 0 {
        Vec::new()
    } else {
        vec![[0, 0, w, h]]
    };
    for hole in holes {
        out = out.into_iter().flat_map(|a| subtract(a, *hole)).collect();
        if out.len() > OPAQUE_MAX {
            return Vec::new();
        }
    }
    out
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
/// `a` less `b`: at most four rectangles (x, y, width, height).
fn subtract(a: [i32; 4], b: [i32; 4]) -> Vec<[i32; 4]> {
    let (ax0, ay0, ax1, ay1) = (a[0], a[1], a[0].saturating_add(a[2]), a[1].saturating_add(a[3]));
    let (bx0, by0, bx1, by1) = (b[0], b[1], b[0].saturating_add(b[2]), b[1].saturating_add(b[3]));
    let (ix0, iy0, ix1, iy1) = (ax0.max(bx0), ay0.max(by0), ax1.min(bx1), ay1.min(by1));
    if ix0 >= ix1 || iy0 >= iy1 {
        return vec![a];
    }
    let mut out = Vec::new();
    if ay0 < iy0 {
        out.push([ax0, ay0, ax1 - ax0, iy0 - ay0]);
    }
    if iy1 < ay1 {
        out.push([ax0, iy1, ax1 - ax0, ay1 - iy1]);
    }
    if ax0 < ix0 {
        out.push([ax0, iy0, ix0 - ax0, iy1 - iy0]);
    }
    if ix1 < ax1 {
        out.push([ix1, iy0, ax1 - ix1, iy1 - iy0]);
    }
    out
}

/// The marked rectangles as last drawn, in whole points (x, y, width, height, radius), in a
/// stable order; at most `RECTS_MAX`. The radius is 0: the compositor cuts them to the window's
/// outline, which is where a window's material has its corners.
fn current() -> Vec<[i32; 5]> {
    let mut rects: Vec<[i32; 5]> = PARTS.with(|m| {
        m.borrow()
            .values()
            .map(|l| l.get())
            .filter(|r| r[2] > 0.0 && r[3] > 0.0)
            .map(|r| {
                let (x0, y0, x1, y1) = (r[0].round(), r[1].round(), (r[0] + r[2]).round(), (r[1] + r[3]).round());
                [x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32, 0]
            })
            .filter(|r| r[2] > 0 && r[3] > 0)
            .collect()
    });
    rects.sort();
    rects.dedup();
    if rects.len() > RECTS_MAX {
        TOO_MANY.with(|said| {
            if !said.replace(true) {
                eprintln!("kit: {} elements are the window's material, over the {RECTS_MAX} the compositor takes; the first {RECTS_MAX} are told", rects.len());
            }
        });
        rects.truncate(RECTS_MAX);
    }
    rects
}

/// After each drawn frame of the window: the rectangles told when they changed, and the
/// compositor's answer read. A change of either asks for one more frame (whose commit carries
/// the rectangles); a change of the answer also runs the view again, for `translucent:` styles.
pub(crate) fn frame_drawn() {
    if !crate::shape::active() {
        return;
    }
    #[cfg(target_os = "linux")]
    {
        let (told, drawn) = wl::declare(current, &Frame { size: SIZE.with(std::cell::Cell::get), radius: crate::shape::radius(), covered: covered() });
        if !told && drawn.is_none() {
            return;
        }
        let Some(h) = crate::HANDLE.get() else { return };
        h.update_if(move |s: &mut Host, tx: &mut rune::Tx| {
            let mut again = false;
            if let Some(drawn) = drawn
                && s.translucent != drawn
            {
                s.translucent = drawn;
                tx.instant();
                again = true;
            }
            if told {
                // Drawn even with nothing changed (present.rs): its commit carries the rectangles.
                tx.after_presented(|_h: &mut Host, _o, _tx: &mut rune::Tx| {});
                again = true;
            }
            again
        });
    }
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
/// The frame just drawn, as the opaque region needs it.
struct Frame {
    size: (f32, f32),
    radius: u32,
    covered: Vec<[i32; 4]>,
}

/// The compositor's answer changed while the window may be drawing nothing (wl's reading
/// thread): a frame, after which `frame_drawn` hands the answer to the view (a frame later
/// still when it turns translucent: the opaque region goes first).
#[cfg(target_os = "linux")]
fn answered(_drawn: bool) {
    let Some(h) = crate::HANDLE.get() else { return };
    h.update_if(move |_s: &mut Host, tx: &mut rune::Tx| {
        tx.after_presented(|_h: &mut Host, _o, _tx: &mut rune::Tx| {});
        true
    });
}

/// The inspect interface's `window` request: what was last told, and the compositor's answer.
pub(crate) fn report() -> serde_json::Value {
    #[cfg(target_os = "linux")]
    if let Some((rects, drawn, opaque)) = wl::told() {
        return serde_json::json!({ "rects": rects, "drawn": drawn, "opaque": opaque });
    }
    serde_json::Value::Null
}

#[cfg(target_os = "linux")]
mod wl {
    use std::cell::RefCell;
    use std::ptr::NonNull;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

    use wayland_client::backend::{Backend, ObjectId};
    use wayland_client::globals::{GlobalListContents, registry_queue_init};
    use wayland_client::protocol::{wl_compositor::WlCompositor, wl_region::WlRegion, wl_registry, wl_surface::WlSurface};
    use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, delegate_noop};

    #[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
    mod proto {
        use wayland_client;
        use wayland_client::protocol::*;
        pub mod __interfaces {
            use wayland_client::backend as wayland_backend;
            use wayland_client::protocol::__interfaces::*;
            wayland_scanner::generate_interfaces!("../../../desktop/compositor/protocols/rouge-material-v1.xml");
        }
        use self::__interfaces::*;
        wayland_scanner::generate_client_code!("../../../desktop/compositor/protocols/rouge-material-v1.xml");
    }
    use proto::rouge_material_manager_v1::{self as mgr, RougeMaterialManagerV1};
    use proto::rouge_material_v1::RougeMaterialV1;

    /// The XML as an input of this file, so a change to it rebuilds the crate.
    const _PROTOCOL: &[u8] = include_bytes!("../../../../desktop/compositor/protocols/rouge-material-v1.xml");

    /// Our objects on the window's own connection.
    struct Marked {
        conn: Connection,
        /// The compositor's answer as the reading thread last had it: 0 not yet, 1 off, 2 on.
        answer: Arc<AtomicU8>,
        /// Tells the reading thread to stop (it does at its next wake).
        stop: Arc<AtomicBool>,
        _manager: RougeMaterialManagerV1,
        surface_ptr: NonNull<std::ffi::c_void>,
        surface: WlSurface,
        compositor: WlCompositor,
        qh: QueueHandle<Answer>,
        material: RougeMaterialV1,
        told: Option<Vec<[i32; 5]>>,
        /// The answer last handed to the view (the form it paints).
        drawn: bool,
        /// The opaque region was cleared for the translucent form, which is handed to the view
        /// at the next frame.
        cleared: bool,
        /// The window's size and the material's rectangles at the frame before.
        last: Option<((f32, f32), Vec<[i32; 4]>)>,
        /// The opaque region as last told; None: not yet.
        opaque: Option<Vec<[i32; 4]>>,
    }

    /// The compositor's answer: whether it draws the blur.
    struct Answer {
        shared: Arc<AtomicU8>,
        /// Whether a change is handed to the view at once (on the reading thread; at the
        /// first roundtrip, the window's own thread reads it in `declare`).
        wake: bool,
    }

    impl Dispatch<RougeMaterialManagerV1, ()> for Answer {
        fn event(s: &mut Self, _: &RougeMaterialManagerV1, e: mgr::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            let mgr::Event::State { drawn } = e;
            let v = if drawn != 0 { 2 } else { 1 };
            if s.shared.swap(v, Ordering::AcqRel) != v && s.wake {
                super::answered(drawn != 0);
            }
        }
    }
    delegate_noop!(Answer: ignore RougeMaterialV1);
    delegate_noop!(Answer: ignore WlSurface);
    delegate_noop!(Answer: ignore WlCompositor);
    delegate_noop!(Answer: ignore WlRegion);

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Answer {
        fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
    }

    thread_local! {
        static MARKED: RefCell<Option<Marked>> = const { RefCell::new(None) };
        /// Made once: none when the window's connection could not give us the objects.
        static GAVE_UP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    impl Marked {
        fn open(display: NonNull<std::ffi::c_void>, surface_ptr: NonNull<std::ffi::c_void>) -> Option<Marked> {
            // SAFETY: the renderer's `wl_display` for its event loop, which outlives the window;
            // we never close it (a connection made from a foreign display does not).
            let backend = unsafe { Backend::from_foreign_display(display.as_ptr().cast()) };
            let conn = Connection::from_backend(backend);
            let (globals, mut queue) = registry_queue_init::<Answer>(&conn).ok()?;
            let qh = queue.handle();
            let manager: RougeMaterialManagerV1 = globals.bind(&qh, 1..=1, ()).ok()?;
            let compositor: WlCompositor = globals.bind(&qh, 1..=4, ()).ok()?;
            // SAFETY: the window's live `wl_surface` (rune::wayland_surface), used on the thread
            // that draws the window, while it is open.
            let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), surface_ptr.as_ptr().cast()) }.ok()?;
            let surface = WlSurface::from_id(&conn, id).ok()?;
            // The window's opaque region is ours from now on (the renderer sets it no more).
            if !rune::wayland_host_owns_opaque_region(true) {
                eprintln!("kit: the window is not transparent; its material keeps the opaque form's region");
            }
            let material = manager.get_material(&surface, &qh, ());
            // The compositor's answer comes with the bind: read it now, so that the first
            // frames already know which form to paint.
            let shared = Arc::new(AtomicU8::new(0));
            let mut answer = Answer { shared: shared.clone(), wake: false };
            queue.roundtrip(&mut answer).ok()?;
            // Then on a thread of ours, which reads the connection with the renderer's own
            // (the library's prepared reads), and hands each change to the view.
            let stop = Arc::new(AtomicBool::new(false));
            let stopped = stop.clone();
            answer.wake = true;
            std::thread::Builder::new()
                .name("kit-material".into())
                .spawn(move || {
                    while !stopped.load(Ordering::Acquire) {
                        if queue.blocking_dispatch(&mut answer).is_err() {
                            break;
                        }
                    }
                })
                .ok()?;
            Some(Marked {
                conn,
                answer: shared,
                stop,
                _manager: manager,
                surface_ptr,
                surface,
                compositor,
                qh,
                material,
                told: None,
                drawn: false,
                cleared: false,
                last: None,
                opaque: None,
            })
        }
    }

    impl Drop for Marked {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Release);
            self.material.destroy();
            let _ = self.conn.flush();
        }
    }

    impl Marked {
        /// The window's opaque region, set for its next commit (a frame is asked by the caller);
        /// whether it changed.
        fn set_opaque(&mut self, rects: Vec<[i32; 4]>) -> bool {
            if self.opaque.as_ref() == Some(&rects) {
                return false;
            }
            if rects.is_empty() {
                self.surface.set_opaque_region(None);
            } else {
                let region = self.compositor.create_region(&self.qh, ());
                for r in &rects {
                    region.add(r[0], r[1], r[2], r[3]);
                }
                self.surface.set_opaque_region(Some(&region));
                region.destroy();
            }
            self.opaque = Some(rects);
            true
        }

        fn has_opaque(&self) -> bool {
            self.opaque.as_ref().is_some_and(|o| !o.is_empty())
        }
    }

    /// The rectangles worked out by `current`, told if they changed; the compositor's answer if
    /// it changed (handed to the view: a frame late when it turns translucent); the opaque region
    /// for the frame (the module's rule). Returns (a frame is wanted, the new answer).
    pub(super) fn declare(current: fn() -> Vec<[i32; 5]>, frame: &super::Frame) -> (bool, Option<bool>) {
        if GAVE_UP.with(std::cell::Cell::get) {
            return (false, None);
        }
        let Some((display, surface)) = rune::wayland_surface() else {
            // The window is closed: its surface, and our object with it, are gone.
            MARKED.with(|m| m.borrow_mut().take());
            return (false, None);
        };
        MARKED.with(|m| {
            let mut m = m.borrow_mut();
            if m.as_ref().is_some_and(|m| m.surface_ptr != surface) {
                // Another surface: the old one's object went with it (only destroy is allowed).
                *m = None;
            }
            if m.is_none() {
                *m = Marked::open(display, surface);
                if m.is_none() {
                    GAVE_UP.with(|g| g.set(true));
                    eprintln!("kit: the window's material could not be told to the compositor; it keeps its opaque form");
                    return (false, None);
                }
            }
            let marked = m.as_mut().unwrap();
            let answer = marked.answer.load(Ordering::Acquire) == 2;
            let mut want = false;
            // The form handed to the view: to opaque at once (its pixels are all opaque, the
            // region may stay smaller for a frame); to translucent once the region is cleared.
            let changed = match (marked.drawn, answer) {
                (true, false) => {
                    marked.drawn = false;
                    marked.cleared = false;
                    Some(false)
                }
                (false, true) if marked.cleared => {
                    marked.drawn = true;
                    marked.cleared = false;
                    Some(true)
                }
                (false, true) => {
                    marked.cleared = true;
                    want = true;
                    None
                }
                _ => None,
            };
            // The opaque region for the next commit.
            let now = (frame.size, frame.covered.clone());
            let steady = marked.last.as_ref() == Some(&now);
            let opaque = if marked.cleared || changed == Some(true) {
                Vec::new()
            } else if changed == Some(false) {
                // The opaque form is painted from the next frame: the whole window a frame later.
                want = true;
                marked.opaque.clone().unwrap_or_default()
            } else if !marked.drawn {
                super::opaque(frame.size, frame.radius, &[])
            } else if steady {
                super::opaque(frame.size, frame.radius, &frame.covered)
            } else {
                Vec::new()
            };
            if marked.drawn && !steady {
                // Changing (or just cleared): none now, and a frame to see it hold still.
                want = true;
            }
            // A new region goes out with a commit: one frame for it.
            want |= marked.set_opaque(opaque);
            marked.last = Some(now);
            let rects = current();
            if marked.told.as_ref() != Some(&rects) {
                let bytes: Vec<u8> = rects.iter().flatten().flat_map(|v| v.to_ne_bytes()).collect();
                marked.material.set_rects(bytes);
                marked.told = Some(rects);
                want = true;
            }
            let _ = marked.conn.flush();
            (want, changed)
        })
    }

    /// While translucent with an opaque region: none, now (`super::layout_may_change`).
    pub(super) fn clear_opaque() {
        MARKED.with(|m| {
            let Ok(mut m) = m.try_borrow_mut() else { return };
            let Some(marked) = m.as_mut() else { return };
            if marked.drawn && marked.has_opaque() {
                // The frame the change is for carries it: none asked here.
                let _ = marked.set_opaque(Vec::new());
                marked.last = None;
                let _ = marked.conn.flush();
            }
        })
    }

    /// What was last told, and the compositor's answer.
    pub(super) fn told() -> Option<(Vec<[i32; 5]>, bool, Vec<[i32; 4]>)> {
        MARKED.with(|m| m.borrow().as_ref().map(|m| (m.told.clone().unwrap_or_default(), m.drawn, m.opaque.clone().unwrap_or_default())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(v: &[[i32; 4]]) -> i64 {
        v.iter().map(|r| i64::from(r[2]) * i64::from(r[3])).sum()
    }

    #[test]
    fn a_window_without_material_is_opaque_but_its_corners() {
        let o = opaque((640.0, 400.0), 18, &[]);
        assert_eq!(area(&o), 640 * 400 - 4 * 18 * 18);
        assert_eq!(opaque((640.0, 400.0), 0, &[]), vec![[0, 0, 640, 400]]);
    }

    #[test]
    fn the_material_is_never_in_the_opaque_region() {
        let holes = [[0, 0, 200, 400], [500, 40, 140, 300]];
        let o = opaque((640.0, 400.0), 18, &holes);
        let hit = |x: i32, y: i32, r: &[i32; 4]| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3];
        for y in 0..400 {
            for x in 0..640 {
                let inside = o.iter().filter(|r| hit(x, y, r)).count();
                assert!(inside <= 1, "({x}, {y}) twice");
                if holes.iter().any(|h| hit(x, y, h)) {
                    assert_eq!(inside, 0, "({x}, {y}) is material");
                }
            }
        }
        assert_eq!(area(&o), 640 * 400 - 200 * 400 - 140 * 300 - 2 * 18 * 18);
    }

    #[test]
    fn too_many_holes_declare_nothing() {
        let holes: Vec<[i32; 4]> = (0..40).map(|i| [i * 15 + 3, i * 9 + 2, 4, 4]).collect();
        assert!(opaque((640.0, 400.0), 0, &holes).is_empty());
    }
}
