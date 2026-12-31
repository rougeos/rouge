//! `rouge_press_v1`: a service of the desktop's asks whether the person has just pressed something in
//! an app, and is given an activation token made for that press (activation.rs, `token_for_press`).
//! Its first caller is the portal service, which opens a web link for a sandboxed app (desktop/portal).

use smithay::{
    reexports::wayland_server::{Client, DataInit, DisplayHandle, New, backend::GlobalId},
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
        wayland_scanner::generate_interfaces!("protocols/rouge-press-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/rouge-press-v1.xml");
}
use proto::{
    rouge_press_manager_v1::{self as mgr, RougePressManagerV1},
    rouge_press_v1::{self as answer, RougePressV1},
};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-press-v1.xml");

pub fn create(dh: &DisplayHandle) -> GlobalId {
    dh.create_global::<Comp, RougePressManagerV1, _>(2, Global)
}

struct Global;
struct Manager;
struct Answer;

impl GlobalDispatch2<RougePressManagerV1, Comp> for Global {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<RougePressManagerV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, Manager);
    }
}

impl Dispatch2<RougePressManagerV1, Comp> for Manager {
    fn request(&self, state: &mut Comp, client: &Client, _: &RougePressManagerV1, req: mgr::Request, _: &DisplayHandle, init: &mut DataInit<'_, Comp>) {
        match req {
            mgr::Request::Destroy => {}
            mgr::Request::GoesTo { token, app } => state.press_goes_to(&token, &app),
            mgr::Request::Ask { id, app } => {
                let object = init.init(id, Answer);
                match state.token_for_press(client.id(), &app) {
                    Some(token) => object.pressed(token),
                    None => object.not_pressed(),
                }
            }
        }
    }
}

impl Dispatch2<RougePressV1, Comp> for Answer {
    fn request(&self, _: &mut Comp, _: &Client, _: &RougePressV1, req: answer::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        match req {
            answer::Request::Destroy => {}
        }
    }
}
