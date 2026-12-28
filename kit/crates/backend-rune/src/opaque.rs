//! A shell surface that nothing is seen through (`isOpaque`, T2220), told to the display server as its
//! opaque region. The renderer opens every shell surface with an alpha channel, so nothing else says it.
//!
//! The region is larger than any surface: what lies in the surface counts, so it is told once and
//! follows the surface's size, at any scale.
//!
//! (A window's is material.rs's, which leaves out its corners and what is translucent in it. Its objects
//! need the material's protocol, which the program that draws the locked screen is not offered.)

use std::ffi::c_void;
use std::ptr::NonNull;

use wayland_client::backend::{Backend, ObjectId};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_compositor::WlCompositor, wl_region::WlRegion, wl_registry, wl_surface::WlSurface};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};

use crate::shape::Held;

struct Objects;
delegate_noop!(Objects: ignore WlCompositor);
delegate_noop!(Objects: ignore WlRegion);

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Objects {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

struct Link {
    conn: Connection,
    queue: EventQueue<Objects>,
    compositor: WlCompositor,
}

thread_local! {
    /// The program's, on the renderer's own connection: made for the first surface that says it, and kept.
    static LINK: Held<Link> = Held::default();
}

fn open(display: NonNull<c_void>) -> Option<Link> {
    // SAFETY: the renderer's `wl_display` for its event loop, which outlives what it shows; we never close
    // it (a connection made from a foreign display does not).
    let backend = unsafe { Backend::from_foreign_display(display.as_ptr().cast()) };
    let conn = Connection::from_backend(backend);
    let (globals, queue) = registry_queue_init::<Objects>(&conn).ok()?;
    let compositor = globals.bind(&queue.handle(), 1..=4, ()).ok()?;
    Some(Link { conn, queue, compositor })
}

/// Whether nothing is seen through `surface`, from its next commit on. On the thread that draws it, and
/// while it is there.
pub(crate) fn tell(display: NonNull<c_void>, surface: NonNull<c_void>, is_opaque: bool) {
    LINK.with(|link| {
        let mut link = link.borrow_mut();
        if link.is_none() {
            *link = open(display);
        }
        let Some(link) = link.as_ref() else { return };
        // SAFETY: the renderer has just said that the surface is there, and it is used here only.
        let Ok(id) = (unsafe { ObjectId::from_ptr(WlSurface::interface(), surface.as_ptr().cast()) }) else { return };
        let Ok(surface) = WlSurface::from_id(&link.conn, id) else { return };
        if is_opaque {
            let all = link.compositor.create_region(&link.queue.handle(), ());
            all.add(0, 0, i32::MAX, i32::MAX);
            surface.set_opaque_region(Some(&all));
            all.destroy();
        } else {
            surface.set_opaque_region(None);
        }
        let _ = link.conn.flush();
    });
}
