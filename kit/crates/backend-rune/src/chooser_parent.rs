//! The handle of a window of the app's, for a dialog of another program to belong to it (Linux;
//! T2943): `xdg-foreign`'s exporter (`zxdg_exporter_v2`), on the connection of the app's windows. The
//! portal takes it as `wayland:<handle>`. Where there is none (no such global, an X11 window), the
//! dialog is asked for without.
//!
//! The window is asked for its handle on the drawing thread, while it is there ([`export`]); the
//! handle is waited for on the thread that asks for the dialog ([`Parent::handle`]), so that the
//! drawing thread waits for no answer of the display server's but the first one's list of globals.
//! The handle names the window until [`Parent`] is dropped.

use std::cell::RefCell;
use std::mem::ManuallyDrop;

use rune_window::platform::wayland::WindowExtWayland;
use rune_window::window::Window;
use wayland_client::backend::{Backend, ObjectId};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry, wl_surface::WlSurface};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};
use wayland_protocols::xdg::foreign::zv2::client::zxdg_exported_v2::{self, ZxdgExportedV2};
use wayland_protocols::xdg::foreign::zv2::client::zxdg_exporter_v2::ZxdgExporterV2;

struct Link {
    conn: Connection,
    registry: EventQueue<Objects>,
    exporter: ZxdgExporterV2,
}

#[derive(Default)]
struct Objects {
    handle: Option<String>,
}

delegate_noop!(Objects: ignore ZxdgExporterV2);

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Objects {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<ZxdgExportedV2, ()> for Objects {
    fn event(objects: &mut Self, _: &ZxdgExportedV2, event: zxdg_exported_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let zxdg_exported_v2::Event::Handle { handle } = event {
            objects.handle = Some(handle);
        }
    }
}

thread_local! {
    /// Made with the first dialog, and never dropped (shape.rs, `Held`). Some of None: it could not be.
    static LINK: RefCell<Option<Option<ManuallyDrop<Link>>>> = const { RefCell::new(None) };
}

impl Link {
    fn open(window: &Window) -> Option<Link> {
        let display = window.wayland_display_ptr()?;
        // SAFETY: the renderer's `wl_display` for its event loop, which outlives the window; we never
        // close it (a connection made from a foreign display does not).
        let backend = unsafe { Backend::from_foreign_display(display.as_ptr().cast()) };
        let conn = Connection::from_backend(backend);
        let (globals, registry) = registry_queue_init::<Objects>(&conn).ok()?;
        let exporter = globals.bind(&registry.handle(), 1..=1, ()).ok()?;
        Some(Link { conn, registry, exporter })
    }
}

/// A window's handle, asked for and perhaps not heard yet.
pub(crate) struct Parent {
    conn: Connection,
    queue: EventQueue<Objects>,
    exported: ZxdgExportedV2,
}

impl Parent {
    /// Waits for the display server's word.
    pub(crate) fn handle(&mut self) -> Option<String> {
        let mut objects = Objects::default();
        self.queue.roundtrip(&mut objects).ok()?;
        objects.handle.filter(|handle| !handle.is_empty())
    }
}

impl Drop for Parent {
    fn drop(&mut self) {
        self.exported.destroy();
        let _ = self.conn.flush();
    }
}

/// On the drawing thread, with a window that is there (`windows::native`).
pub(crate) fn export(window: &Window) -> Option<Parent> {
    LINK.with(|link| {
        let mut link = link.borrow_mut();
        let link = link.get_or_insert_with(|| Link::open(window).map(ManuallyDrop::new)).as_mut()?;
        // (It says nothing to us but of outputs that come and go, which would pile up.)
        let _ = link.registry.dispatch_pending(&mut Objects::default());
        // SAFETY: the window's live `wl_surface`, used on the thread that draws the window, before
        // it is released.
        let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), window.wayland_surface_ptr()?.as_ptr().cast()) }.ok()?;
        let surface = WlSurface::from_id(&link.conn, id).ok()?;
        let queue = link.conn.new_event_queue::<Objects>();
        let exported = link.exporter.export_toplevel(&surface, &queue.handle(), ());
        let _ = link.conn.flush();
        Some(Parent { conn: link.conn.clone(), queue, exported })
    })
}
