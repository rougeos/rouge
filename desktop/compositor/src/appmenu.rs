//! A TRIAL for T741, NOT FOR LANDING: which apps name their menu to a compositor that is not KDE's.
//!
//! Offers `org_kde_kwin_appmenu_manager` (protocols/kde-appmenu.xml, upstream's file under its MIT header) to
//! every client and writes one line for each thing a client does with it. It keeps nothing and shows nothing.

use smithay::{
    reexports::wayland_server::{Client, DataInit, DisplayHandle, New, Resource, protocol::wl_surface::WlSurface},
    wayland::{Dispatch2, GlobalDispatch2, compositor::with_states, shell::xdg::XdgToplevelSurfaceData},
};

use crate::{clients, state::Comp};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;
    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/kde-appmenu.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/kde-appmenu.xml");
}
use proto::{
    org_kde_kwin_appmenu::{self as menu, OrgKdeKwinAppmenu},
    org_kde_kwin_appmenu_manager::{self as mgr, OrgKdeKwinAppmenuManager},
};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/kde-appmenu.xml");

pub struct Manager;
pub struct Menu(WlSurface);

pub fn offer(dh: &DisplayHandle) {
    dh.create_global::<Comp, OrgKdeKwinAppmenuManager, _>(2, Manager);
}

/// The client as the connection has it, not as it says.
fn who(client: &Client, dh: &DisplayHandle) -> String {
    let pid = client.get_credentials(dh).map_or(-1, |c| c.pid);
    format!("pid={pid} sandbox={:?}", clients::app_of(client).and_then(|a| a.id.clone()))
}

/// What its window is called at that moment.
fn window(surface: &WlSurface) -> String {
    with_states(surface, |s| {
        s.data_map.get::<XdgToplevelSurfaceData>().map_or("no toplevel yet".to_string(), |d| {
            let d = d.lock().unwrap();
            format!("app_id={:?} title={:?}", d.app_id, d.title)
        })
    })
}

impl GlobalDispatch2<OrgKdeKwinAppmenuManager, Comp> for Manager {
    fn bind(&self, _: &mut Comp, dh: &DisplayHandle, client: &Client, res: New<OrgKdeKwinAppmenuManager>, init: &mut DataInit<'_, Comp>) {
        tracing::info!("TRIAL appmenu bind {}", who(client, dh));
        init.init(res, Manager);
    }
}

impl Dispatch2<OrgKdeKwinAppmenuManager, Comp> for Manager {
    fn request(&self, _: &mut Comp, client: &Client, _: &OrgKdeKwinAppmenuManager, req: mgr::Request, dh: &DisplayHandle, init: &mut DataInit<'_, Comp>) {
        if let mgr::Request::Create { id, surface } = req {
            tracing::info!("TRIAL appmenu create {} surface={} {}", who(client, dh), surface.id(), window(&surface));
            init.init(id, Menu(surface));
        }
    }
}

impl Dispatch2<OrgKdeKwinAppmenu, Comp> for Menu {
    fn request(&self, _: &mut Comp, client: &Client, _: &OrgKdeKwinAppmenu, req: menu::Request, dh: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        let who = who(client, dh);
        match req {
            menu::Request::SetAddress { service_name, object_path } => {
                tracing::info!("TRIAL appmenu set_address {who} surface={} service={service_name:?} path={object_path:?} {}", self.0.id(), window(&self.0));
            }
            menu::Request::Release => tracing::info!("TRIAL appmenu release {who} surface={}", self.0.id()),
        }
    }
}
