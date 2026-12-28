//! Where an app's menus are (T741; kit/docs/proposals/app-commands-on-the-desktop.md).
//!
//! An app says which object on the session bus has a window's menus, by KDE's
//! `org_kde_kwin_appmenu_manager` (protocols/kde-appmenu.xml), as Qt does under any desktop
//! that offers it. The compositor keeps that address and calls nobody: it has no part in the bus.
//!
//! - **Who is told:** the one piece whose file says `app_menus = yes`, of the window in front
//!   alone (feed.rs), and with it whose window that is. An app gets nothing by the interface.
//! - **It is a claim.** Any app can name another's menus. Whoever reads them first asks the bus
//!   whether that connection is this client's.
//! - **Which counts:** the one given last for the surface, before or after it became a window. Qt
//!   gives one, takes it back and gives another while its window opens. It ends when the object
//!   that gave it goes, unless another has given one since.
//! - **Bounds:** one address for each surface, of a form the bus knows and of at most `LONGEST`
//!   bytes for each part; any other is none.

use std::cell::RefCell;

use smithay::{
    reexports::wayland_server::{
        Client, DataInit, DisplayHandle, New, Resource, Weak,
        backend::{ClientId, ObjectId},
        protocol::wl_surface::WlSurface,
    },
    wayland::{Dispatch2, GlobalDispatch2, compositor::with_states},
};

use crate::{
    clients,
    state::{ClientState, Comp},
};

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
    org_kde_kwin_appmenu::{self as menus, OrgKdeKwinAppmenu},
    org_kde_kwin_appmenu_manager::{self as manager, OrgKdeKwinAppmenuManager},
};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/kde-appmenu.xml");

/// The bus's own bound for a name, and ours for a path, which it has none for.
const LONGEST: usize = 255;

/// The object on the session bus that has a window's menus, as its app says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menus {
    pub service: String,
    pub path: String,
}

impl Menus {
    fn new(service: String, path: String) -> Option<Self> {
        (is_name(&service) && is_path(&path)).then_some(Self { service, path })
    }
}

/// A connection's name on the bus, its own (`:1.42`) or one it asked for (`org.example.App`).
fn is_name(s: &str) -> bool {
    let (rest, is_own) = s.strip_prefix(':').map_or((s, false), |r| (r, true));
    let is_part = |p: &str| {
        !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b)) && (is_own || !p.as_bytes()[0].is_ascii_digit())
    };
    s.len() <= LONGEST && rest.contains('.') && rest.split('.').all(is_part)
}

fn is_path(s: &str) -> bool {
    let is_part = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    s.len() <= LONGEST && s.strip_prefix('/').is_some_and(|r| r.is_empty() || r.split('/').all(is_part))
}

/// What is kept with a surface: the address that counts, and the object that gave it.
type Given = RefCell<Option<(ObjectId, Menus)>>;

/// Where a window's menus are, if its app said.
pub fn menus_of(surface: &WlSurface) -> Option<Menus> {
    with_states(surface, |s| s.data_map.get::<Given>()?.borrow().as_ref().map(|(_, m)| m.clone()))
}

/// What `by` says now of the surface's menus: whether another address counts since.
fn says(given: &mut Option<(ObjectId, Menus)>, by: &ObjectId, menus: Option<Menus>) -> bool {
    let before = given.as_ref().map(|(_, m)| m.clone());
    match menus {
        Some(m) => *given = Some((by.clone(), m)),
        None if given.as_ref().is_some_and(|(o, _)| o == by) => *given = None,
        None => {}
    }
    before.as_ref() != given.as_ref().map(|(_, m)| m)
}

/// Whose window it is, for the piece that is told of its menus: the process of a program in no
/// sandbox, as the connection has it, or what its sandbox said of an app.
pub fn client_told(surface: &WlSurface) -> serde_json::Value {
    let Some(client) = surface.client() else { return serde_json::Value::Null };
    match clients::app_of(&client) {
        Some(app) => serde_json::json!({"sandbox": app.told()}),
        None => serde_json::json!({"process": client.get_data::<ClientState>().and_then(|d| d.process?.pid())}),
    }
}

pub struct Manager;

/// What has the address of this surface's menus.
pub struct Object(Weak<WlSurface>);

pub fn offer(dh: &DisplayHandle) {
    dh.create_global::<Comp, OrgKdeKwinAppmenuManager, _>(2, Manager);
}

impl Object {
    fn says(&self, state: &mut Comp, by: &ObjectId, menus: Option<Menus>) {
        // (Of a surface that has gone nothing is kept.)
        let Ok(surface) = self.0.upgrade() else { return };
        let is_another = with_states(&surface, |s| {
            s.data_map.insert_if_missing(Given::default);
            says(&mut s.data_map.get::<Given>().unwrap().borrow_mut(), by, menus)
        });
        if is_another {
            state.feed_menus_changed(&surface);
        }
    }
}

impl GlobalDispatch2<OrgKdeKwinAppmenuManager, Comp> for Manager {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<OrgKdeKwinAppmenuManager>, init: &mut DataInit<'_, Comp>) {
        init.init(res, Manager);
    }
}

impl Dispatch2<OrgKdeKwinAppmenuManager, Comp> for Manager {
    fn request(
        &self, _: &mut Comp, _: &Client, _: &OrgKdeKwinAppmenuManager, req: manager::Request, _: &DisplayHandle, init: &mut DataInit<'_, Comp>,
    ) {
        if let manager::Request::Create { id, surface } = req {
            init.init(id, Object(surface.downgrade()));
        }
    }
}

impl Dispatch2<OrgKdeKwinAppmenu, Comp> for Object {
    fn request(&self, state: &mut Comp, _: &Client, object: &OrgKdeKwinAppmenu, req: menus::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        if let menus::Request::SetAddress { service_name, object_path } = req {
            self.says(state, &object.id(), Menus::new(service_name, object_path));
        }
    }

    /// By its request, or with its client.
    fn destroyed(&self, state: &mut Comp, _: ClientId, object: &OrgKdeKwinAppmenu) {
        self.says(state, &object.id(), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_has_the_bus_s_form_and_a_bound() {
        for good in [":1.42", ":1.0", "org.example.App", "a.b", "org.example-app._x", ":1.42.7"] {
            assert!(is_name(good), "{good}");
        }
        let long = |n: usize| format!("a.{}", "b".repeat(n - 2));
        assert!(is_name(&long(LONGEST)) && !is_name(&long(LONGEST + 1)));
        for bad in ["", ":", ":1", "org", "org.", ".org", "org..a", "org.1a", "org.example/App", "org.exa mple", "org.é", ":1.4\n2", "::1.2"] {
            assert!(!is_name(bad), "{bad:?}");
        }
        for good in ["/", "/MenuBar/1", "/com/canonical/menu/1", "/_a"] {
            assert!(is_path(good), "{good}");
        }
        let long = |n: usize| format!("/{}", "a".repeat(n - 1));
        assert!(is_path(&long(LONGEST)) && !is_path(&long(LONGEST + 1)));
        for bad in ["", "MenuBar", "/a/", "//", "/a//b", "/a-b", "/a b", "/é", "/a\n"] {
            assert!(!is_path(bad), "{bad:?}");
        }
        assert!(Menus::new(":1.2".into(), "a".into()).is_none() && Menus::new("a".into(), "/a".into()).is_none());
    }
}
