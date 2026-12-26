//! `rouge_restore_v1`: an app asks which of its windows are to come back (T426;
//! kit/docs/proposals/restoring-apps.md, "How `restore` reaches it";
//! protocols/rouge-restore-v1.xml), and which may still come at all (T1771, version 2;
//! "Which windows are forgotten").
//!
//! - **Who asks** is the app that its unit names (awake.rs), as for the windows'
//!   names (sessions.rs). A session of another app has nothing for it, as one that
//!   nobody knows. An app in a sandbox is not offered it (globals.rs).
//! - **A program outside a sandbox** can pose as any app (D183), and so learn the
//!   names of its windows if it knows the session's id, which is in no log and in
//!   the app's own folder only.
//! - **The answer waits** until it is decided what comes back, and for no longer than
//!   that takes at a sign-in (restore.rs).
//! - **What it costs an app that asks again and again:** a search among the windows
//!   that are to come back, `places::ALL` at the most. For those that may still come it is
//!   five times that, with the windows that are open.
//! - **More than `HELD` names** are not told, and never a part of them: it is said that nobody
//!   knows. What the desktop keeps of an app is far less, so those are open windows.

use std::{collections::BTreeSet, sync::OnceLock};

use smithay::{
    reexports::wayland_server::{Client, DataInit, DisplayHandle, New, Resource, backend::GlobalId},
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
    rouge_restore_held_v1::{self as held, RougeRestoreHeldV1},
    rouge_restore_manager_v1::{self as mgr, RougeRestoreManagerV1},
    rouge_restore_waiting_v1::{self as wait, RougeRestoreWaitingV1},
};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-restore-v1.xml");

/// How many names of windows that may still come an app is told.
const HELD: usize = 1024;

pub struct Manager;
/// None: it is nobody that anything is kept for.
pub struct Waiting(Option<Asker>);
pub type Question = RougeRestoreWaitingV1;
/// The app that asks, and its session. None: nothing is kept for it.
pub struct Held(Option<(String, String)>);
pub type HeldQuestion = RougeRestoreHeldV1;

struct Asker {
    app: String,
    session: String,
    /// The windows that it was told of.
    told: OnceLock<Vec<String>>,
}

pub fn global(dh: &DisplayHandle) -> GlobalId {
    dh.create_global::<Comp, RougeRestoreManagerV1, _>(2, Manager)
}

/// `names`: the windows of this app's session that are to come back.
pub fn answer(question: &Question, names: impl FnOnce(&str, &str) -> Vec<String>) {
    let asker = question.data::<Waiting>().and_then(|w| w.0.as_ref());
    let names = asker.map(|a| names(&a.app, &a.session)).unwrap_or_default();
    for name in &names {
        question.window(name.clone());
    }
    question.done();
    if let Some(asker) = asker {
        _ = asker.told.set(names);
    }
}

/// `names`: the windows of this app's session that may still come. None: nobody knows.
pub fn answer_held(question: &HeldQuestion, names: impl FnOnce(&str, &str) -> Option<BTreeSet<String>>) {
    let asker = question.data::<Held>().and_then(|h| h.0.as_ref());
    let Some(names) = asker.and_then(|(app, session)| names(app, session)).filter(|names| names.len() <= HELD) else { return question.unknown() };
    for name in names {
        question.window(name);
    }
    question.done();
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
        let app = client.get_data::<ClientState>().and_then(awake::id_of).map(str::to_string);
        match (req, app) {
            (mgr::Request::GetWaiting { id, session }, Some(app)) => {
                state.restore_asked(init.init(id, Waiting(Some(Asker { app, session, told: OnceLock::new() }))));
            }
            (mgr::Request::GetWaiting { id, .. }, None) => init.init(id, Waiting(None)).done(),
            (mgr::Request::GetHeld { id, session }, Some(app)) => state.restore_held_asked(init.init(id, Held(Some((app, session))))),
            (mgr::Request::GetHeld { id, .. }, None) => init.init(id, Held(None)).unknown(),
            _ => {}
        }
    }
}

impl Dispatch2<RougeRestoreHeldV1, Comp> for Held {
    fn request(&self, _: &mut Comp, _: &Client, _: &RougeRestoreHeldV1, _: held::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {}
}

impl Dispatch2<RougeRestoreWaitingV1, Comp> for Waiting {
    fn request(
        &self, state: &mut Comp, _: &Client, _: &RougeRestoreWaitingV1, req: wait::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>,
    ) {
        if let (wait::Request::Brought, Some(Asker { app, session, told })) = (req, &self.0) {
            state.restore_answered(app, session, told.get().map_or(&[], Vec::as_slice));
        }
    }
}
