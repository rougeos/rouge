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
}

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

/// After the window's tree is built: forget the nodes that left it.
pub(crate) fn after_build(h: &Host) {
    if !crate::shape::active() {
        return;
    }
    PARTS.with(|m| m.borrow_mut().retain(|id, _| h.tree.nodes.get(id).is_some_and(|n| n.props.is_window_material)));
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
        let (told, drawn) = wl::declare(current);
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

/// The compositor's answer changed while the window may be drawing nothing (wl's reading
/// thread): the view runs again with it.
#[cfg(target_os = "linux")]
fn answered(drawn: bool) {
    let Some(h) = crate::HANDLE.get() else { return };
    h.update_if(move |s: &mut Host, tx: &mut rune::Tx| {
        if s.translucent == drawn {
            return false;
        }
        s.translucent = drawn;
        tx.instant();
        true
    });
}

/// The inspect interface's `window` request: what was last told, and the compositor's answer.
pub(crate) fn report() -> serde_json::Value {
    #[cfg(target_os = "linux")]
    if let Some((rects, drawn)) = wl::told() {
        return serde_json::json!({ "rects": rects, "drawn": drawn });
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
    use wayland_client::protocol::{wl_registry, wl_surface::WlSurface};
    use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};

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
        material: RougeMaterialV1,
        told: Option<Vec<[i32; 5]>>,
        /// The answer last handed to the view.
        drawn: bool,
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
            // SAFETY: the window's live `wl_surface` (rune::wayland_surface), used on the thread
            // that draws the window, while it is open.
            let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), surface_ptr.as_ptr().cast()) }.ok()?;
            let surface = WlSurface::from_id(&conn, id).ok()?;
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
            Some(Marked { conn, answer: shared, stop, _manager: manager, surface_ptr, material, told: None, drawn: false })
        }
    }

    impl Drop for Marked {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Release);
            self.material.destroy();
            let _ = self.conn.flush();
        }
    }

    /// The rectangles worked out by `current`, told if they changed; the compositor's answer if
    /// it changed. Returns (told, the new answer).
    pub(super) fn declare(current: fn() -> Vec<[i32; 5]>) -> (bool, Option<bool>) {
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
            let drawn = marked.answer.load(Ordering::Acquire) == 2;
            let changed = (drawn != marked.drawn).then_some(drawn);
            marked.drawn = drawn;
            let rects = current();
            if marked.told.as_ref() == Some(&rects) {
                return (false, changed);
            }
            let bytes: Vec<u8> = rects.iter().flatten().flat_map(|v| v.to_ne_bytes()).collect();
            marked.material.set_rects(bytes);
            marked.told = Some(rects);
            let _ = marked.conn.flush();
            (true, changed)
        })
    }

    /// What was last told, and the compositor's answer.
    pub(super) fn told() -> Option<(Vec<[i32; 5]>, bool)> {
        MARKED.with(|m| m.borrow().as_ref().map(|m| (m.told.clone().unwrap_or_default(), m.drawn)))
    }
}
