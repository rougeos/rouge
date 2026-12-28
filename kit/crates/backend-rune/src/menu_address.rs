//! Where the menus of the app's windows are, told to our compositor (Linux; T741;
//! docs/proposals/app-commands-on-the-desktop.md, "One menu, there and back"). The menus themselves are on the
//! session bus (bus/menus.rs). The protocol is KDE's `org_kde_kwin_appmenu_manager` (desktop/compositor/
//! protocols/kde-appmenu.xml); the only file that names it.
//!
//! - **On our desktop alone** (`shape::active`), and only where it takes them. On another one a program that is
//!   not checked would ask for them, and nothing is on the bus.
//! - **After the window's first frame**, so that nothing of it is in the way of an app's start. The address is told
//!   once the object is there to be asked.
//! - **For as long as the renderer has the window.** One that is opened again after its release has another number
//!   and another object: whoever still knows the old one finds none.

use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use kit_core::protocol::Event;
use kit_core::{NodeId, ROOT};
use serde_json::Value;

use crate::bus::menus;
use crate::host::{Host, Slot};
use crate::shape::Held;
use crate::windows::{self, PerWindow};

pub(crate) const MANAGER: &str = "org_kde_kwin_appmenu_manager";

/// Of a window.
#[derive(Default)]
struct Of {
    /// What it draws, and its menus as last published; none where nothing was.
    node: Cell<Option<NodeId>>,
    menus: RefCell<Option<Arc<Value>>>,
    /// The bus does not have those yet.
    is_due: Cell<bool>,
    /// It has drawn a frame.
    is_drawn: Cell<bool>,
    /// Its number on the bus, once it has menus there.
    number: Cell<Option<u32>>,
    /// Dropped as the window is released or goes; what is left at the thread's end is not (shape.rs, `Held`).
    told: Held<wl::Address>,
}

thread_local! {
    static WINDOWS: PerWindow<Of> = const { PerWindow::new() };
}

fn of(slot: Slot) -> std::rc::Rc<Of> {
    WINDOWS.with(|all| all.of(slot))
}

/// After a batch, once each window has what it draws: the menus of those that draw another root now, or whose
/// menus were published again or are gone. Also of one that is closed, as it may open again without a batch.
pub(crate) fn after_batch(h: &Host) {
    if !crate::shape::takes_menus() {
        return;
    }
    for slot in windows::all() {
        let (node, ours) = (windows::node_of(slot), of(slot));
        let menus = h.tree().commands_kept(node.unwrap_or(ROOT));
        let is_another_root = ours.node.replace(node) != node;
        let before = ours.menus.replace(menus.clone());
        if is_another_root || before.as_ref().map(Arc::as_ptr) != menus.as_ref().map(Arc::as_ptr) {
            ours.is_due.set(true);
            publish(slot, &ours);
        }
    }
}

/// A frame of the window was drawn.
pub(crate) fn frame_drawn(slot: Slot) {
    if crate::shape::takes_menus() {
        let ours = of(slot);
        if !ours.is_drawn.replace(true) {
            publish(slot, &ours);
        }
    }
}

fn publish(slot: Slot, ours: &Of) {
    if !ours.is_drawn.get() || !ours.is_due.get() || windows::native(slot).is_none() {
        return;
    }
    ours.is_due.set(false);
    let menus = ours.menus.borrow().clone().unwrap_or_default();
    // An app that has no menus is not on the bus for them.
    if ours.number.get().is_none() && menus["menus"].as_array().is_none_or(Vec::is_empty) {
        return;
    }
    static NUMBERS: AtomicU32 = AtomicU32::new(1);
    let number = ours.number.get().unwrap_or_else(|| NUMBERS.fetch_add(1, Ordering::Relaxed));
    ours.number.set(Some(number));
    menus::publish(number, menus::Published { root: ours.node.get(), menus });
}

/// The object of a window is on the bus (on the bus's thread): the compositor is told where.
pub(crate) fn is_there(number: u32, name: String, path: String) {
    with(number, move |slot, ours| *ours.told.borrow_mut() = windows::native(slot).and_then(|window| wl::tell(&window, &name, &path)));
}

/// The desktop has pressed an item of a window's menus, published as it drew `root` (on the bus's thread). After
/// whatever the window was told before: the keyboard comes back to it first.
pub(crate) fn pressed(number: u32, root: Option<NodeId>, item: u32) {
    with(number, move |slot, _| {
        if let Some(press) = press(item, root, windows::node_of(slot)) {
            crate::emit(press);
        }
    });
}

/// Nothing where the window draws another root by now: its items are not that one's.
fn press(item: u32, root: Option<NodeId>, drawn: Option<NodeId>) -> Option<Event> {
    (root == drawn).then_some(Event::MenuItem { number: item, root })
}

/// On the drawing thread, with the window that has this number; not once it is released.
fn with(number: u32, then: impl FnOnce(Slot, &Of) + Send + 'static) {
    let Some(h) = crate::HANDLE.get() else { return };
    h.app.update_if(move |_: &mut Host, _: &mut rune::Tx| {
        let all = WINDOWS.with(PerWindow::all);
        if let Some((slot, ours)) = all.iter().find(|(_, ours)| ours.number.get() == Some(number)) {
            then(*slot, ours);
        }
        false
    });
}

/// The window is about to be destroyed: its address goes first, then its object.
pub(crate) fn released(slot: Slot) {
    if !crate::shape::takes_menus() {
        return;
    }
    let ours = of(slot);
    ours.told.borrow_mut().take();
    ours.is_drawn.set(false);
    // (For the one that may be opened again in its place.)
    ours.is_due.set(true);
    if let Some(number) = ours.number.take() {
        menus::gone(number);
    }
}

/// A further window's go with it.
pub(crate) fn forget(slot: Slot) {
    released(slot);
    WINDOWS.with(|all| all.forget(slot));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_is_pressed_only_in_the_root_that_published_it() {
        assert_eq!(press(12, Some(7), Some(7)), Some(Event::MenuItem { number: 12, root: Some(7) }));
        assert_eq!(press(12, None, None), Some(Event::MenuItem { number: 12, root: None }));
        for (root, drawn) in [(Some(7), Some(8)), (Some(7), None), (None, Some(7))] {
            assert_eq!(press(12, root, drawn), None);
        }
    }
}

mod wl {
    use std::cell::RefCell;
    use std::mem::ManuallyDrop;

    use rune_window::platform::wayland::WindowExtWayland;
    use rune_window::window::Window;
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
            wayland_scanner::generate_interfaces!("../../../desktop/compositor/protocols/kde-appmenu.xml");
        }
        use self::__interfaces::*;
        wayland_scanner::generate_client_code!("../../../desktop/compositor/protocols/kde-appmenu.xml");
    }
    use proto::org_kde_kwin_appmenu::OrgKdeKwinAppmenu;
    use proto::org_kde_kwin_appmenu_manager::OrgKdeKwinAppmenuManager;

    /// The XML as an input of this file, so a change to it rebuilds the crate.
    const _PROTOCOL: &[u8] = include_bytes!("../../../../desktop/compositor/protocols/kde-appmenu.xml");

    /// The manager, on the connection of the app's windows. (They have one between them, which the renderer's event loop
    /// makes and keeps for as long as it runs.)
    struct Link {
        conn: Connection,
        queue: EventQueue<Objects>,
        manager: OrgKdeKwinAppmenuManager,
    }

    struct Objects;
    delegate_noop!(Objects: ignore OrgKdeKwinAppmenuManager);
    delegate_noop!(Objects: ignore OrgKdeKwinAppmenu);

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Objects {
        fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
    }

    thread_local! {
        /// Made with the first address, and never dropped (shape.rs, `Held`). Some of None: it could not be.
        static LINK: RefCell<Option<Option<ManuallyDrop<Link>>>> = const { RefCell::new(None) };
    }

    impl Link {
        fn open(window: &Window) -> Option<Link> {
            let display = window.wayland_display_ptr()?;
            // SAFETY: the renderer's `wl_display` for its event loop, which outlives the window; we never
            // close it (a connection made from a foreign display does not).
            let backend = unsafe { Backend::from_foreign_display(display.as_ptr().cast()) };
            let conn = Connection::from_backend(backend);
            let (globals, queue) = registry_queue_init::<Objects>(&conn).ok()?;
            let manager = globals.bind(&queue.handle(), 1..=2, ()).ok()?;
            Some(Link { conn, queue, manager })
        }
    }

    /// The address of a window's menus, as the compositor has it. It has none once this is dropped.
    pub(super) struct Address {
        object: OrgKdeKwinAppmenu,
        conn: Connection,
    }

    impl Drop for Address {
        fn drop(&mut self) {
            self.object.release();
            let _ = self.conn.flush();
        }
    }

    pub(super) fn tell(window: &Window, name: &str, path: &str) -> Option<Address> {
        LINK.with(|link| {
            let mut link = link.borrow_mut();
            let link = link.get_or_insert_with(|| Link::open(window).map(ManuallyDrop::new)).as_mut()?;
            // (It says nothing to us but of outputs that come and go, which would pile up.)
            let _ = link.queue.dispatch_pending(&mut Objects);
            // SAFETY: the window's live `wl_surface` (`windows::native`), used on the thread that draws the
            // window, before it is released.
            let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), window.wayland_surface_ptr()?.as_ptr().cast()) }.ok()?;
            let surface = WlSurface::from_id(&link.conn, id).ok()?;
            let object = link.manager.create(&surface, &link.queue.handle(), ());
            object.set_address(name.to_owned(), path.to_owned());
            let _ = link.conn.flush();
            Some(Address { object, conn: link.conn.clone() })
        })
    }
}
