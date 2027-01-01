//! What of an app stays out of captures, told to our compositor through its `rouge_capture_v1`
//! (desktop/compositor/protocols/rouge-capture-v1.xml; the compositor's side is desktop/compositor/
//! src/capture.rs; docs/proposals/hidden-from-captures.md, T1139). The only file that names the
//! protocol. On a desktop that does not offer it, and on macOS, nothing happens.
//!
//! - **A window** says it as a whole (`<Window isHiddenFromCaptures>`).
//! - **A password field** says it by itself, for where it is drawn: a secure input or one of
//!   `PasswordInput`, in a window or a shell surface. Its place is read as each frame is drawn, so it
//!   follows the field as it moves and scrolls, cut to what scrolls or clips it. Where what clips it
//!   cannot be read, the whole of its place is said: more is hidden, never less.
//! - **In a popup that left its window** the popup as a whole is hidden, from before its first frame.
//!
//! A window's mark is told just before the frame that shows it is handed over ([`frame_ready`]), so
//! that the frame's own commit carries it, as the window's shape is (shape.rs). A shell surface has no
//! such moment: it is told after the frame, and one more is asked for.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;

use kit_core::NodeId;
use kit_core::protocol::Kind;
use kit_core::style::Env;
use kit_core::tree::Node;
use rune::El;

use crate::host::{Host, Slot};
use crate::live::shared;
use crate::windows::PerWindow;

/// The protocol's bound on a region's rectangles. With more fields than that the surface as a whole
/// is hidden.
#[cfg(target_os = "linux")]
const RECTS_MAX: usize = 64;

/// A password field of a window or a shell surface.
struct Field {
    id: NodeId,
    /// What scrolls or clips it, inside the overlay it is in.
    clips: Vec<NodeId>,
    /// The overlays it is in: one of them may be a popup.
    within: Vec<NodeId>,
}

/// What is to be said of one window or shell surface, as last built.
#[derive(Default)]
struct Made {
    /// The app said that the window is hidden.
    is_hidden: Cell<bool>,
    /// Its password fields.
    fields: RefCell<Vec<Field>>,
    /// Those nodes, whose drawn place is asked for.
    read: RefCell<HashSet<NodeId>>,
    #[cfg(target_os = "linux")]
    marked: crate::shape::Held<wl::Marked>,
}

thread_local! {
    static MADE: PerWindow<Made> = const { PerWindow::new() };
}

fn of(slot: Slot) -> std::rc::Rc<Made> {
    MADE.with(|all| all.of(slot))
}

/// Whether a node is a password field: what is typed in it is nobody else's to see.
pub(crate) fn is_secret(n: &Node) -> bool {
    n.kind == Kind::Input && (n.props.secure || n.props.password.is_some())
}

/// What the app says of its window. Whether it is to be drawn again for that.
pub(crate) fn said(slot: Slot, is_hidden: bool) -> bool {
    of(slot).is_hidden.replace(is_hidden) != is_hidden
}

/// Before the tree is built: which password fields it draws, and what clips each.
pub(crate) fn before_build(h: &Host, env: &Env) {
    if cfg!(not(target_os = "linux")) || !crate::shape::on_window_thread() {
        return;
    }
    let tree = h.tree();
    let is_drawn = |id: NodeId| tree.root_of(id).is_some_and(|root| h.draws(root));
    let fields: Vec<Field> = tree
        .nodes
        .iter()
        .filter(|(id, n)| is_secret(n) && is_drawn(**id))
        .map(|(&id, n)| {
            let (mut clips, mut within) = (Vec::new(), Vec::new());
            let (mut node, mut node_id) = (n, id);
            for _ in 0..256 {
                if node.props.overlay.is_some() {
                    within.push(node_id);
                }
                let at = node.parent;
                let Some(up) = tree.nodes.get(&at).filter(|_| at != node_id) else { break };
                // What opens over the rest is clipped by nothing around it.
                let is_clipping = || matches!(up.kind, Kind::Scroll | Kind::VList | Kind::TList) || h.overrides().effective_style(&tree, at, env).0.clip == Some(true);
                if within.is_empty() && is_clipping() {
                    clips.push(at);
                }
                (node, node_id) = (up, at);
            }
            Field { id, clips, within }
        })
        .collect();
    let made = of(h.slot);
    *made.read.borrow_mut() = fields.iter().flat_map(|f| std::iter::once(f.id).chain(f.clips.iter().copied())).collect();
    *made.fields.borrow_mut() = fields;
}

/// A node as it is built: a password field, or what clips one, has its drawn place published.
pub(crate) fn element(e: El, slot: Slot, n: &Node, id: NodeId) -> El {
    if cfg!(not(target_os = "linux")) || !crate::shape::on_window_thread() || !of(slot).read.borrow().contains(&id) {
        return e;
    }
    // An element has one place to publish to: another's is not taken, and the field is then hidden
    // where it is, clipped by one thing less.
    let p = &n.props;
    if !is_secret(n) && (p.is_window_material || p.moves_window || p.window_controls.is_some()) {
        return e;
    }
    let live = shared().rects.entry(id).or_insert_with(|| rune::Live::new([0.0; 4])).clone();
    e.drawn_rect_into(&live)
}

/// The part of `r` (x, y, width, height) inside `clip`; none when nothing is.
fn cut(r: [f32; 4], clip: [f32; 4]) -> Option<[f32; 4]> {
    let (x0, y0) = (r[0].max(clip[0]), r[1].max(clip[1]));
    let (x1, y1) = ((r[0] + r[2]).min(clip[0] + clip[2]), (r[1] + r[3]).min(clip[1] + clip[3]));
    (x1 > x0 && y1 > y0).then_some([x0, y0, x1 - x0, y1 - y0])
}

/// Where the fields are drawn now, in whole points, outward. `is_popup`: an overlay that is in a
/// popup, whose surface draws what is in it.
fn places(made: &Made, rect_of: impl Fn(NodeId) -> Option<[f32; 4]>, is_popup: impl Fn(NodeId) -> bool) -> Vec<[i32; 4]> {
    let shown = |r: &[f32; 4]| r[2] > 0.0 && r[3] > 0.0;
    let mut places: Vec<[i32; 4]> = made
        .fields
        .borrow()
        .iter()
        .filter(|f| !f.within.iter().any(|&o| is_popup(o)))
        .filter_map(|Field { id, clips, .. }| {
            let field = rect_of(*id).filter(shown)?;
            // (A clip that has not been read cuts nothing.)
            clips.iter().filter_map(|&c| rect_of(c).filter(shown)).try_fold(field, cut)
        })
        .map(|r| {
            let (x, y) = (r[0].floor(), r[1].floor());
            [x as i32, y as i32, ((r[0] + r[2]).ceil() - x) as i32, ((r[1] + r[3]).ceil() - y) as i32]
        })
        .collect();
    places.sort_unstable();
    places
}

/// Just before a frame of the window is handed over: what changed, told with that frame's commit.
pub(crate) fn frame_ready(slot: Slot) {
    #[cfg(target_os = "linux")]
    wl::declare(slot);
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
}

/// After each drawn frame of a window or a shell surface: what was not told with it, and one more
/// frame whose commit carries it.
pub(crate) fn frame_drawn(slot: Slot) {
    #[cfg(target_os = "linux")]
    if wl::declare(slot) {
        crate::drawers::draw_anyway(slot);
    }
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
}

/// The surface of `slot` is about to be destroyed: our object for it goes first.
pub(crate) fn released(slot: Slot) {
    #[cfg(target_os = "linux")]
    drop(of(slot).marked.borrow_mut().take());
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
}

/// A further window's goes with it, and a shell surface's as it is closed.
pub(crate) fn forget(slot: Slot) {
    released(slot);
    MADE.with(|all| all.forget(slot));
}

/// Popup `node` of `slot` has, or is about to have, content with a password field or without: its
/// surface (the renderer's `wl_display` and `wl_surface`) is hidden as a whole, or is not.
#[cfg(all(feature = "overlay-surfaces", target_os = "linux"))]
pub(crate) fn popup(slot: Slot, node: NodeId, wayland: Option<(*mut std::ffi::c_void, *mut std::ffi::c_void)>, has_secret: bool) {
    wl::popup(slot, node, wayland, has_secret);
}

/// The popups for which `is_gone` says so go: our objects for them first.
#[cfg(feature = "overlay-surfaces")]
pub(crate) fn popups_gone(is_gone: impl Fn((Slot, NodeId)) -> bool) {
    #[cfg(target_os = "linux")]
    wl::popups_gone(is_gone);
    #[cfg(not(target_os = "linux"))]
    let _ = is_gone;
}

#[cfg(target_os = "linux")]
mod wl {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::ptr::NonNull;
    use std::rc::Rc;

    use kit_core::NodeId;
    use wayland_client::backend::{Backend, ObjectId};
    use wayland_client::globals::{GlobalListContents, registry_queue_init};
    use wayland_client::protocol::{wl_compositor::WlCompositor, wl_region::WlRegion, wl_registry, wl_surface::WlSurface};
    use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};

    use super::{RECTS_MAX, of, places};
    use crate::host::Slot;
    use crate::live::shared;
    use crate::shape::Held;
    use crate::windows;

    #[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
    mod proto {
        use wayland_client;
        use wayland_client::protocol::*;
        pub mod __interfaces {
            use wayland_client::backend as wayland_backend;
            use wayland_client::protocol::__interfaces::*;
            wayland_scanner::generate_interfaces!("../../../desktop/compositor/protocols/rouge-capture-v1.xml");
        }
        use self::__interfaces::*;
        wayland_scanner::generate_client_code!("../../../desktop/compositor/protocols/rouge-capture-v1.xml");
    }
    use proto::rouge_capture_manager_v1::RougeCaptureManagerV1;
    use proto::rouge_capture_v1::RougeCaptureV1;

    /// The XML as an input of this file, so a change to it rebuilds the crate.
    const _PROTOCOL: &[u8] = include_bytes!("../../../../desktop/compositor/protocols/rouge-capture-v1.xml");

    struct Answer;
    delegate_noop!(Answer: ignore RougeCaptureManagerV1);
    delegate_noop!(Answer: ignore RougeCaptureV1);
    delegate_noop!(Answer: ignore WlSurface);
    delegate_noop!(Answer: ignore WlCompositor);
    delegate_noop!(Answer: ignore WlRegion);

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Answer {
        fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
    }

    /// The program's: the manager on the renderer's own connection. The protocol has no events.
    struct Link {
        conn: Connection,
        queue: RefCell<EventQueue<Answer>>,
        manager: RougeCaptureManagerV1,
        compositor: WlCompositor,
        qh: QueueHandle<Answer>,
    }

    thread_local! {
        static LINK: Held<Rc<Link>> = Held::default();
        /// The desktop offers no such protocol.
        static IS_NOT_OFFERED: Cell<bool> = const { Cell::new(false) };
        /// The popups that are hidden, by their window's slot and their overlay's node.
        #[cfg(feature = "overlay-surfaces")]
        static POPUPS: Held<HashMap<(Slot, NodeId), Said>> = Held::default();
    }

    impl Link {
        fn open(display: NonNull<c_void>) -> Option<Link> {
            // SAFETY: the renderer's `wl_display` for its event loop, which outlives what it shows;
            // we never close it (a connection made from a foreign display does not).
            let backend = unsafe { Backend::from_foreign_display(display.as_ptr().cast()) };
            let conn = Connection::from_backend(backend);
            let (globals, queue) = registry_queue_init::<Answer>(&conn).ok()?;
            let qh = queue.handle();
            let manager = globals.bind(&qh, 1..=1, ()).ok()?;
            let compositor = globals.bind(&qh, 1..=4, ()).ok()?;
            Some(Link { conn, queue: RefCell::new(queue), manager, compositor, qh })
        }

        /// The program's, made when there is none; none on a desktop without the protocol.
        fn get(display: NonNull<c_void>) -> Option<Rc<Link>> {
            if IS_NOT_OFFERED.get() {
                return None;
            }
            LINK.with(|link| {
                let mut link = link.borrow_mut();
                if link.is_none() {
                    *link = Link::open(display).map(Rc::new);
                    IS_NOT_OFFERED.set(link.is_none());
                }
                link.clone()
            })
        }
    }

    /// Our object for a surface, and what was told of it.
    struct Said {
        link: Rc<Link>,
        object: RougeCaptureV1,
        is_whole: bool,
        rects: Vec<[i32; 4]>,
    }

    impl Said {
        /// `surface`: live, as the renderer has just said.
        fn new(display: NonNull<c_void>, surface: NonNull<c_void>) -> Option<Said> {
            let link = Link::get(display)?;
            // SAFETY: the renderer has just said that the surface is there, and it is used here only:
            // what is told of it later is told of our own object.
            let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), surface.as_ptr().cast()) }.ok()?;
            let surface = WlSurface::from_id(&link.conn, id).ok()?;
            let object = link.manager.get_capture(&surface, &link.qh, ());
            Some(Said { link, object, is_whole: false, rects: Vec::new() })
        }

        /// Set for the surface's next commit; whether it changed.
        fn tell(&mut self, is_whole: bool, rects: Vec<[i32; 4]>) -> bool {
            if (self.is_whole, &self.rects) == (is_whole, &rects) {
                return false;
            }
            let region = (!rects.is_empty()).then(|| {
                let region = self.link.compositor.create_region(&self.link.qh, ());
                rects.iter().for_each(|&[x, y, w, h]| region.add(x, y, w, h));
                region
            });
            self.object.set_hidden(region.as_ref(), is_whole.into());
            region.iter().for_each(WlRegion::destroy);
            (self.is_whole, self.rects) = (is_whole, rects);
            let _ = self.link.queue.borrow_mut().dispatch_pending(&mut Answer);
            let _ = self.link.conn.flush();
            true
        }
    }

    impl Drop for Said {
        fn drop(&mut self) {
            self.object.destroy();
            let _ = self.link.conn.flush();
        }
    }

    /// A window's or a shell surface's.
    pub(super) struct Marked {
        said: Said,
        at: At,
    }

    /// Which of the renderer's surfaces it is for: another in its place gets another object.
    #[derive(PartialEq, Clone, Copy)]
    enum At {
        Window(NonNull<c_void>),
        Shell(u64),
    }

    /// The surface `slot` is shown in now, if it is there.
    fn surface_of(slot: Slot) -> Option<(At, NonNull<c_void>, NonNull<c_void>)> {
        use rune_window::platform::wayland::WindowExtWayland;
        if crate::shell::active() {
            let (display, surface, number) = crate::shell::of_slot(slot)?.wayland_surface()?;
            return Some((At::Shell(number), display, surface));
        }
        // None once it is released: its surface, and our object with it, are gone.
        let window = windows::native(slot)?;
        let (display, surface) = window.wayland_display_ptr().zip(window.wayland_surface_ptr())?;
        Some((At::Window(surface), display, surface))
    }

    /// Whether overlay `node` of `slot` is in a popup that was told of.
    fn is_popup(slot: Slot, node: NodeId) -> bool {
        #[cfg(feature = "overlay-surfaces")]
        return POPUPS.with(|popups| popups.borrow().as_ref().is_some_and(|p| p.contains_key(&(slot, node))));
        #[cfg(not(feature = "overlay-surfaces"))]
        {
            let _ = (slot, node);
            false
        }
    }

    /// Tells what changed since the last time; whether anything did.
    pub(super) fn declare(slot: Slot) -> bool {
        let made = of(slot);
        let rects = {
            let lives = shared();
            places(&made, |id| lives.rects.get(&id).map(|l| l.get()), |node| is_popup(slot, node))
        };
        let is_over = rects.len() > RECTS_MAX;
        let (is_whole, rects) = (made.is_hidden.get() || is_over, if is_over { Vec::new() } else { rects });
        let mut marked = made.marked.borrow_mut();
        // Nothing to say, and nothing was said: no object, and the desktop is not asked.
        if marked.is_none() && !is_whole && rects.is_empty() {
            return false;
        }
        let Some((at, display, surface)) = surface_of(slot) else { return false };
        if marked.as_ref().is_some_and(|m| m.at != at) {
            *marked = None;
        }
        if marked.is_none() {
            *marked = Said::new(display, surface).map(|said| Marked { said, at });
        }
        marked.as_mut().is_some_and(|m| m.said.tell(is_whole, rects))
    }

    #[cfg(feature = "overlay-surfaces")]
    pub(super) fn popup(slot: Slot, node: NodeId, wayland: Option<(*mut c_void, *mut c_void)>, has_secret: bool) {
        POPUPS.with(|popups| {
            let mut popups = popups.borrow_mut();
            let popups = popups.get_or_insert_default();
            if let Some(said) = popups.get_mut(&(slot, node)) {
                said.tell(has_secret, Vec::new());
                return;
            }
            let Some((display, surface)) = wayland.and_then(|(d, s)| NonNull::new(d).zip(NonNull::new(s))) else { return };
            // Kept for every popup once there is a field in one: a field may leave it and come back.
            if has_secret && let Some(mut said) = Said::new(display, surface) {
                said.tell(true, Vec::new());
                popups.insert((slot, node), said);
            }
        });
    }

    #[cfg(feature = "overlay-surfaces")]
    pub(super) fn popups_gone(is_gone: impl Fn((Slot, NodeId)) -> bool) {
        POPUPS.with(|popups| {
            if let Some(popups) = popups.borrow_mut().as_mut() {
                popups.retain(|&at, _| !is_gone(at));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[test]
    fn a_field_is_said_where_it_shows_through_what_clips_it() {
        let made = Made::default();
        let field = |id, clips, within| Field { id, clips, within };
        *made.fields.borrow_mut() = vec![field(1, vec![10], vec![]), field(2, vec![10], vec![]), field(3, vec![], vec![]), field(4, vec![11], vec![20])];
        let rects = HashMap::from([
            (1, [10.5, 90.0, 200.0, 24.0]),  // half past the scroll view's foot
            (2, [10.0, 300.0, 200.0, 24.0]), // scrolled out of it
            (3, [0.0, 0.0, 0.0, 0.0]),       // not drawn
            (4, [1.0, 2.0, 3.0, 4.0]),       // its clip was not read: the whole of it
            (10, [0.0, 0.0, 400.0, 100.0]),
        ]);
        assert_eq!(places(&made, |id| rects.get(&id).copied(), |_| false), [[1, 2, 3, 4], [10, 90, 201, 10]]);
        assert_eq!(places(&made, |id| rects.get(&id).copied(), |o| o == 20), [[10, 90, 201, 10]]);
    }
}
