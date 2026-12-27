//! How an overlay's popup leaves (T769), told to the compositor through its `rouge_popup_exit_v1`
//! (desktop/compositor/protocols/rouge-popup-exit-v1.xml).
//!
//! A popup that closes is destroyed at once: until it is, the keyboard and the next press are its.
//! So it cannot fade itself, and our compositor does, from the popup's last picture, for a popup
//! that was told so while it was open. With any other compositor there is nothing to tell, and the
//! popup goes at once.
//!
//! The objects are ours, on the renderer's own connection, made with the first popup and released
//! with a window, any of the app's, as the shape's are (shape.rs, `Held`). The next popup makes them
//! again; what was told of an open one stays told.

use std::ffi::c_void;

use rune::popup::{PopupHost, PopupId};
use wayland_client::backend::{Backend, ObjectId};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry, wl_surface::WlSurface};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};

use crate::shape::Held;

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("../../../desktop/compositor/protocols/rouge-popup-exit-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("../../../desktop/compositor/protocols/rouge-popup-exit-v1.xml");
}
use proto::rouge_popup_exit_manager_v1::{Exit, RougePopupExitManagerV1};

/// The XML as an input of this file, so a change to it rebuilds the crate.
const _PROTOCOL: &[u8] = include_bytes!("../../../../desktop/compositor/protocols/rouge-popup-exit-v1.xml");

struct Objects;
delegate_noop!(Objects: ignore RougePopupExitManagerV1);

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Objects {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

struct Told {
    conn: Connection,
    _queue: EventQueue<Objects>,
    manager: RougePopupExitManagerV1,
}

thread_local! {
    /// Looked for until a window goes; within, none: the compositor has no such object.
    static TOLD: Held<Option<Told>> = Held::default();
}

fn open(display: *mut c_void) -> Option<Told> {
    // SAFETY: the renderer's `wl_display` for its event loop, which outlives the window; we never
    // close it (a connection made from a foreign display does not).
    let backend = unsafe { Backend::from_foreign_display(display.cast()) };
    let conn = Connection::from_backend(backend);
    let (globals, queue) = registry_queue_init::<Objects>(&conn).ok()?;
    let manager = globals.bind(&queue.handle(), 1..=2, ()).ok()?;
    Some(Told { conn, _queue: queue, manager })
}

/// The popup `id` has done its work and is drawn a moment more (`finish`, T1592): its grab ends and
/// no input reaches it, so the caller may destroy it later. `false` where the compositor cannot:
/// then it goes at once, as any popup does.
pub(crate) fn finish(host: &PopupHost, id: PopupId) -> bool {
    on_surface(host, id, |manager, surface| {
        let can = manager.version() >= 2;
        if can {
            manager.finish(surface);
        }
        can
    })
    .unwrap_or(false)
}

/// Runs `f` on the open popup `id`'s surface, where the compositor has our object.
fn on_surface<R>(host: &PopupHost, id: PopupId, f: impl FnOnce(&RougePopupExitManagerV1, &WlSurface) -> R) -> Option<R> {
    let (display, surface) = host.wayland_surface(id)?;
    TOLD.with(|t| {
        let mut t = t.borrow_mut();
        let t = t.get_or_insert_with(|| open(display)).as_ref()?;
        // SAFETY: the open popup's live `wl_surface`, used here only, on the windows' thread.
        let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), surface.cast()) }.ok()?;
        let surface = WlSurface::from_id(&t.conn, id).ok()?;
        let done = f(&t.manager, &surface);
        let _ = t.conn.flush();
        Some(done)
    })
}

/// The open popup `id` leaves by the standard exit when it goes, or goes at once. What is told last
/// holds. With reduced motion the compositor fades it in place, whatever it was told.
pub(crate) fn tell(host: &PopupHost, id: PopupId, leaves: bool) {
    on_surface(host, id, |manager, surface| manager.set_exit(surface, if leaves { Exit::Standard } else { Exit::None }));
}

/// A window is about to be destroyed (`windows::released`, which calls this): it may be the last.
pub(crate) fn window_released() {
    if let Some(Some(t)) = TOLD.with(|t| t.borrow_mut().take()) {
        t.manager.destroy();
        let _ = t.conn.flush();
    }
}
