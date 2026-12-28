//! Where the dock has the small pictures of the minimized windows (Linux, on our compositor; T2393): the
//! elements with a `window_picture` are told to the compositor through its `rouge_window_pictures_v1`
//! (desktop/compositor/protocols/rouge-window-pictures-v1.xml; the compositor's side is
//! desktop/compositor/src/pictures.rs), which draws each picture there. The picture itself never comes here.
//!
//! Only in a program of shell surfaces, and the compositor draws them in the dock's alone. The places are told
//! as the material's rectangles are (material.rs): with the frame that has them where they land at once, and one
//! frame late as an element appears and while it moves on a curve. With another compositor there is nobody to tell.
//!
//! Our objects are kept as the material's are: by the surface's slot, for the surface that it is shown in now.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr::NonNull;
use std::rc::Rc;

use kit_core::NodeId;
use kit_core::props::WindowPicture;
use kit_core::style::Env;
use kit_core::tree::Node;
use rune::{Cx, El, OverlayHandle};
use wayland_client::backend::{Backend, ObjectId};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry, wl_surface::WlSurface};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};

use crate::host::{Host, Slot};
use crate::material::{Mark, Part, has_area};
use crate::shape::Held;
use crate::windows::PerWindow;

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("../../../desktop/compositor/protocols/rouge-window-pictures-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("../../../desktop/compositor/protocols/rouge-window-pictures-v1.xml");
}
use proto::{rouge_window_pictures_manager_v1::RougeWindowPicturesManagerV1, rouge_window_pictures_v1::RougeWindowPicturesV1};

/// The XML as an input of this file, so a change to it rebuilds the crate.
const _PROTOCOL: &[u8] = include_bytes!("../../../../desktop/compositor/protocols/rouge-window-pictures-v1.xml");

/// The most places the compositor takes, and how many of its units a point is.
const PLACES_MAX: usize = 64;
const UNITS: f32 = 256.0;

/// A place as it is told.
type Told = [i32; 13];

struct Place {
    part: Part,
    picture: WindowPicture,
}

impl Place {
    /// `at`: in points of the surface.
    fn told(&self, at: [f32; 4]) -> Option<Told> {
        let units = |v: f32| (v * UNITS).round() as i32;
        let [x, y, w, h] = at.map(units);
        let [fx, fy, fw, fh, fr] = self.picture.front.unwrap_or_default().map(units);
        let window = self.picture.window;
        has_area(&at).then_some([(window >> 32) as i32, window as i32, x, y, w, h, units(self.part.corner.unwrap_or(0) as f32), fx, fy, fw, fh, fr, units(self.picture.shade)])
    }
}

/// Of one surface.
#[derive(Default)]
struct Made {
    places: RefCell<HashMap<NodeId, Place>>,
    ours: Held<Ours>,
}

/// The compositor's object for the places on a surface.
struct Ours {
    link: Rc<Link>,
    overlay: OverlayHandle<Host>,
    /// The renderer's number of the surface it is for.
    number: u64,
    object: RougeWindowPicturesV1,
    told: Vec<Told>,
}

impl Drop for Ours {
    fn drop(&mut self) {
        self.object.destroy();
        let _ = self.link.conn.flush();
    }
}

/// On the renderer's own connection. Nothing is ever said to us there: the queue is kept and not read.
struct Link {
    conn: Connection,
    queue: EventQueue<Objects>,
    manager: RougeWindowPicturesManagerV1,
}

struct Objects;
delegate_noop!(Objects: ignore RougeWindowPicturesManagerV1);
delegate_noop!(Objects: ignore RougeWindowPicturesV1);

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Objects {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

thread_local! {
    static MADE: PerWindow<Made> = const { PerWindow::new() };
    /// Made with the first place, and kept as the connection is. Within, none: the compositor has no such object.
    static LINK: Held<Option<Rc<Link>>> = Held::default();
}

impl Link {
    fn open(display: NonNull<c_void>) -> Option<Rc<Link>> {
        // SAFETY: the renderer's `wl_display` for its event loop, which outlives what it shows; we never
        // close it (a connection made from a foreign display does not).
        let backend = unsafe { Backend::from_foreign_display(display.as_ptr().cast()) };
        let conn = Connection::from_backend(backend);
        let (globals, queue) = registry_queue_init::<Objects>(&conn).ok()?;
        let manager = globals.bind(&queue.handle(), 1..=1, ()).ok()?;
        Some(Rc::new(Link { conn, queue, manager }))
    }
}

impl Ours {
    /// For the surface that `slot` is shown in now.
    fn open(slot: Slot) -> Option<Ours> {
        let overlay = crate::shell::of_slot(slot)?;
        let (display, surface, number) = overlay.wayland_surface()?;
        let link = LINK.with(|l| l.borrow_mut().get_or_insert_with(|| Link::open(display)).clone())?;
        // SAFETY: the renderer has just said that the surface is there, and it is used here only, on the thread
        // that draws it.
        let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), surface.as_ptr().cast()) }.ok()?;
        let surface = WlSurface::from_id(&link.conn, id).ok()?;
        let object = link.manager.get_window_pictures(&surface, &link.queue.handle(), ());
        Some(Ours { link, overlay, number, object, told: Vec::new() })
    }

    /// Of a surface that is gone nothing may be told (the protocol's `gone`).
    fn is_there(&self) -> bool {
        self.overlay.wayland_surface().is_some_and(|(_, _, now)| now == self.number)
    }
}

impl Made {
    /// The places for the surface's next commit; whether they changed.
    fn tell(&self, slot: Slot, places: impl Iterator<Item = Told>) -> bool {
        // (In a stable order. The compositor ends a program that names more.)
        let mut places: Vec<Told> = places.collect();
        places.sort();
        places.truncate(PLACES_MAX);
        let mut ours = self.ours.borrow_mut();
        if ours.as_ref().is_some_and(|o| !o.is_there()) {
            *ours = None;
        }
        if ours.is_none() && !places.is_empty() {
            *ours = Ours::open(slot);
        }
        let Some(ours) = ours.as_mut().filter(|o| o.told != places) else { return false };
        ours.object.set_places(places.iter().flatten().flat_map(|v| v.to_ne_bytes()).collect());
        let _ = ours.link.conn.flush();
        ours.told = places;
        true
    }
}

/// A node as it is built: when it is a picture's place, where it is drawn is published. `lands`: as the
/// material's (material.rs).
pub(crate) fn element(e: El, slot: Slot, n: &Node, id: NodeId, lands: bool) -> El {
    // (One that is a place no more is let go of as the next frame is built.)
    let Some(picture) = n.props.window_picture.filter(|_| crate::shell::active()) else { return e };
    let made = MADE.with(|all| all.of(slot));
    let mut places = made.places.borrow_mut();
    let place = places.entry(id).or_insert_with(|| Place { part: Part::new(), picture });
    place.picture = picture;
    place.part.lands = lands;
    e.drawn_rect_into(&place.part.drawn)
}

/// The places of the frame being built, told for that frame's own commit: where it draws them, or, of one that
/// moves on a curve, where the last one did.
pub(crate) fn before_build(h: &Host, cx: &Cx<Host>, env: &Env) {
    if !crate::shell::active() {
        return;
    }
    let made = MADE.with(|all| all.of(h.slot));
    let tree = h.tree();
    let is_told = {
        let mut places = made.places.borrow_mut();
        places.retain(|id, _| tree.nodes.get(id).is_some_and(|n| n.props.window_picture.is_some()) && tree.root_of(*id).is_some_and(|root| h.draws(root)));
        let told = places.iter_mut().filter_map(|(id, place)| {
            let node = tree.nodes.get(id)?;
            place.picture = node.props.window_picture?;
            let mark = Mark::of(h, cx, env, *id, node)?;
            let is_there = place.part.lay(&mark);
            place.told(if is_there { mark.to } else { place.part.drawn.get() })
        });
        made.tell(h.slot, told)
    };
    if is_told {
        // The renderer draws no frame for what it does not paint itself: one is asked, whose commit has it.
        crate::drawers::draw_anyway(h.slot);
    }
}

/// After each drawn frame: the places as it drew them, told when they are others, for one more frame's commit.
pub(crate) fn frame_drawn(slot: Slot) {
    let made = MADE.with(|all| all.of(slot));
    let is_told = {
        let mut places = made.places.borrow_mut();
        places.values_mut().for_each(|p| p.part.is_now_drawn());
        made.tell(slot, places.values().filter_map(|p| p.told(p.part.seen())))
    };
    if is_told {
        crate::drawers::draw_anyway(slot);
    }
}

/// The surface of `slot` is about to be closed: our object for it goes first.
pub(crate) fn forget(slot: Slot) {
    MADE.with(|all| {
        drop(all.of(slot).ours.borrow_mut().take());
        all.forget(slot);
    });
}

/// The inspect interface's `window` request: what was last told of each surface that has some, by its name, a
/// place as the protocol has it.
pub(crate) fn report() -> serde_json::Value {
    let all = MADE.with(PerWindow::all);
    all.iter().filter_map(|(slot, made)| Some((crate::shell::name_of(*slot)?, serde_json::json!(made.ours.borrow().as_ref()?.told)))).collect()
}
