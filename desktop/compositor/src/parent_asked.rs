//! `rouge_parent_v1`: the portal service asks which window of an app its file dialog goes over, where
//! the app named none (T2844; docs/activation.md, "A dialog that names no window"). The answer is a
//! handle as an app gives one out (foreign.rs), so everything about a dialog with a parent then holds.

use std::iter::once;

use smithay::{
    desktop::Window,
    reexports::wayland_server::{Client, DataInit, DisplayHandle, New, backend::{ClientId, GlobalId}},
    wayland::{Dispatch2, GlobalDispatch2},
};

use crate::{
    awake::is_flatpak_app,
    dialogs::parents,
    state::{ClientState, Comp, client_id},
};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;
    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-parent-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/rouge-parent-v1.xml");
}
use proto::{
    rouge_parent_manager_v1::{self as mgr, RougeParentManagerV1},
    rouge_parent_v1::{self as answer, RougeParentV1},
};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-parent-v1.xml");

pub fn create(dh: &DisplayHandle) -> GlobalId {
    dh.create_global::<Comp, RougeParentManagerV1, _>(1, Global)
}

struct Global;
struct Manager;
/// The handle it gave, if it gave one.
struct Answer(Option<String>);

impl Comp {
    /// The window of `app` that a dialog for it goes over: the one with the keyboard, or that the
    /// dialog with the keyboard belongs to; else the topmost on a desktop in sight; else the topmost on
    /// one out of sight. Whichever way, it is one that can be named: of the app, which only one in
    /// Flatpak's sandbox has, by the sandbox's own id; shown on a desktop (so mapped); not minimized,
    /// as a hidden app's windows are; and a toplevel, which a handle is made for.
    pub(crate) fn window_to_ask_over(&self, app: &str) -> Option<Window> {
        let is_apps = |w: &Window| {
            let data = client_id(w).and_then(|c| self.dh.backend_handle().get_client_data(c).ok());
            data.is_some_and(|d| d.downcast_ref::<ClientState>().is_some_and(|c| is_flatpak_app(c, app)))
        };
        let can_be_named = |w: &Window| w.toplevel().is_some() && self.space.all().any(|shown| shown == w) && !self.is_minimized(w) && is_apps(w);
        let front = self.keyboard_window().ok().flatten().and_then(|w| once(w.clone()).chain(parents(&w)).find(|w| can_be_named(w)));
        let topmost = |in_sight: bool| self.space.all().rev().find(|w| self.space.is_in_sight(w) == in_sight && can_be_named(w)).cloned();
        front.or_else(|| topmost(true)).or_else(|| topmost(false))
    }
}

impl GlobalDispatch2<RougeParentManagerV1, Comp> for Global {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<RougeParentManagerV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, Manager);
    }
}

impl Dispatch2<RougeParentManagerV1, Comp> for Manager {
    fn request(&self, state: &mut Comp, client: &Client, _: &RougeParentManagerV1, req: mgr::Request, _: &DisplayHandle, init: &mut DataInit<'_, Comp>) {
        match req {
            mgr::Request::Destroy => {}
            mgr::Request::Ask { id, app } => {
                // At most as many stand as an app may give out (foreign.rs).
                let handle = state.window_to_ask_over(&app).and_then(|w| state.handle_for(client, w.toplevel()?.wl_surface()));
                let object = init.init(id, Answer(handle.clone()));
                match handle {
                    Some(handle) => object.parent(handle),
                    None => object.none(),
                }
            }
        }
    }
}

impl Dispatch2<RougeParentV1, Comp> for Answer {
    fn request(&self, _: &mut Comp, _: &Client, _: &RougeParentV1, req: answer::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        match req {
            answer::Request::Destroy => {}
        }
    }

    fn destroyed(&self, state: &mut Comp, _: ClientId, _: &RougeParentV1) {
        if let Some(handle) = &self.0 {
            state.handle_ends(handle);
        }
    }
}
