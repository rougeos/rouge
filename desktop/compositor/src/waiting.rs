//! `rouge_restore_v1`: an app asks which of its windows are to come back (T426;
//! kit/docs/proposals/restoring-apps.md, "How `restore` reaches it";
//! protocols/rouge-restore-v1.xml).
//!
//! - **Who asks** is the app that its unit names (awake.rs), as for the windows'
//!   names (sessions.rs). A session of another app has nothing for it, as one that
//!   nobody knows. An app in a sandbox is not offered it (globals.rs).
//! - **A program outside a sandbox** can pose as any app (D183), and so learn the
//!   names of its windows if it knows the session's id, which is in no log and in
//!   the app's own folder only.
//! - **What it costs an app that asks again and again:** a search among the windows
//!   that are to come back, `places::ALL` at the most.

use smithay::{
    reexports::wayland_server::{Client, DataInit, DisplayHandle, New, backend::GlobalId},
    wayland::{Dispatch2, GlobalDispatch2},
};

use crate::{
    awake,
    state::{ClientState, Comp},
};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;
    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-restore-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/rouge-restore-v1.xml");
}
use proto::{
    rouge_restore_manager_v1::{self as mgr, RougeRestoreManagerV1},
    rouge_restore_waiting_v1::{self as wait, RougeRestoreWaitingV1},
};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-restore-v1.xml");

pub struct Manager;
/// Who asked, and for which session. None: nobody that anything is kept for.
pub struct Waiting(Option<(String, String)>);

pub fn global(dh: &DisplayHandle) -> GlobalId {
    dh.create_global::<Comp, RougeRestoreManagerV1, _>(1, Manager)
}

impl GlobalDispatch2<RougeRestoreManagerV1, Comp> for Manager {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<RougeRestoreManagerV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, Manager);
    }
}

impl Dispatch2<RougeRestoreManagerV1, Comp> for Manager {
    fn request(
        &self, state: &mut Comp, client: &Client, _: &RougeRestoreManagerV1, req: mgr::Request, _: &DisplayHandle, init: &mut DataInit<'_, Comp>,
    ) {
        let mgr::Request::GetWaiting { id, session } = req else { return };
        let app = client.get_data::<ClientState>().and_then(awake::id_of).map(str::to_string);
        let names = app.as_ref().map(|app| state.restore_asked(app, &session)).unwrap_or_default();
        let waiting = init.init(id, Waiting(app.map(|app| (app, session))));
        for name in names {
            waiting.window(name);
        }
        waiting.done();
    }
}

impl Dispatch2<RougeRestoreWaitingV1, Comp> for Waiting {
    fn request(
        &self, state: &mut Comp, _: &Client, _: &RougeRestoreWaitingV1, req: wait::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>,
    ) {
        if let (wait::Request::Brought, Some((app, session))) = (req, &self.0) {
            state.restore_answered(app, session);
        }
    }
}
