//! `rouge_quit_v1` (protocols/rouge-quit-v1.xml): Task Manager names running copies of apps by their
//! starts, and closing.rs asks their windows to close. This file is the protocol's end alone.
//!
//! Who is offered it is globals.rs's: the program whose unit, as it connected, is named after the
//! image's Task Manager (awake.rs, `app_by_unit`), and no sandboxed app. A program of the person's
//! own can give a unit that name; it can end any unit at the service manager already.

use std::sync::Mutex;

use smithay::{
    reexports::wayland_server::{Client, DataInit, DisplayHandle, New, Resource, backend::GlobalId},
    wayland::{Dispatch2, GlobalDispatch2},
};

use crate::state::Comp;

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;
    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-quit-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/rouge-quit-v1.xml");
}
use proto::{
    rouge_quit_manager_v1::{self as mgr, RougeQuitManagerV1},
    rouge_quit_order_v1::{self as order, RougeQuitOrderV1},
};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-quit-v1.xml");

/// The app that is offered the manager.
pub const TASK_MANAGER: &str = "com.rougeos.TaskManager";
/// The most starts in one order: more copies than a person has running.
const STARTS: usize = 256;

pub struct Manager;
/// The starts named so far; None once it was committed.
pub struct Named(Mutex<Option<Vec<String>>>);
pub type QuitOrder = RougeQuitOrderV1;

pub fn global(dh: &DisplayHandle) -> GlobalId {
    dh.create_global::<Comp, RougeQuitManagerV1, _>(1, Manager)
}

impl GlobalDispatch2<RougeQuitManagerV1, Comp> for Manager {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<RougeQuitManagerV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, Manager);
    }
}

impl Dispatch2<RougeQuitManagerV1, Comp> for Manager {
    fn request(&self, _: &mut Comp, _: &Client, _: &RougeQuitManagerV1, req: mgr::Request, _: &DisplayHandle, init: &mut DataInit<'_, Comp>) {
        if let mgr::Request::GetOrder { id } = req {
            init.init(id, Named(Mutex::new(Some(Vec::new()))));
        }
    }
}

impl Dispatch2<RougeQuitOrderV1, Comp> for Named {
    fn request(&self, state: &mut Comp, client: &Client, order: &RougeQuitOrderV1, req: order::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        let mut named = self.0.lock().unwrap();
        match req {
            order::Request::Add { start } => {
                if let Some(starts) = named.as_mut().filter(|s| s.len() < STARTS) {
                    starts.push(start);
                }
            }
            order::Request::Commit => {
                if let Some(starts) = named.take() {
                    state.quit_copies(client.id(), order.clone(), &starts);
                }
            }
            order::Request::Destroy => {}
        }
    }
}

/// What an order's object is told.
pub fn tell(order: &QuitOrder, word: Word) {
    if !order.is_alive() {
        return;
    }
    match word {
        Word::Asked => order.asked(),
        Word::NoWindow => order.no_window(),
        Word::Refused => order.refused(),
        Word::Kept => order.kept(),
        Word::Done => order.done(),
    }
}

#[derive(Clone, Copy)]
pub enum Word {
    Asked,
    NoWindow,
    Refused,
    Kept,
    Done,
}
