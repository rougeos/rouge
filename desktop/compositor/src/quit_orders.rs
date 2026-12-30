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
/// The most copies in one order, and the most units that they have between them.
const COPIES: u32 = 64;
const STARTS: usize = 256;

pub struct Manager;
/// The units' starts named so far, each with its copy's number; None once it was committed.
pub struct Named(Mutex<Option<Vec<(u32, String)>>>);
pub type QuitOrder = RougeQuitOrderV1;

pub fn global(dh: &DisplayHandle) -> GlobalId {
    dh.create_global::<Comp, RougeQuitManagerV1, _>(2, Manager)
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
            order::Request::Add { copy, start } => {
                if let Some(starts) = named.as_mut().filter(|s| s.len() < STARTS && copy < COPIES) {
                    // What is no start's id names nothing; its copy is answered all the same.
                    let is_start = start.len() == 32 && start.bytes().all(|b| b.is_ascii_hexdigit());
                    starts.push((copy, if is_start { start } else { String::new() }));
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
        Word::Asked(copy) => order.asked(copy),
        Word::NoWindow(copy) => order.no_window(copy),
        Word::Refused => order.refused(),
        // (A version 1 order knows `kept` alone.)
        Word::Stays { copy, answers, .. } if order.version() >= 2 => order.stays(copy, answers.into()),
        Word::Stays { copy, is_given_up: true, .. } => order.kept(copy),
        Word::Stays { .. } => {}
        Word::Done => order.done(),
    }
}

#[derive(Clone, Copy)]
pub enum Word {
    Asked(u32),
    NoWindow(u32),
    Refused,
    /// A copy stays. `is_given_up`: the order asks its window no more, as `kept` says.
    Stays { copy: u32, answers: bool, is_given_up: bool },
    Done,
}
