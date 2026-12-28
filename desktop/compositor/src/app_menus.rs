//! Where an app's menus are (T741; kit/docs/proposals/app-commands-on-the-desktop.md).
//!
//! An app says which object on the session bus has a window's menus, by KDE's
//! `org_kde_kwin_appmenu_manager` (protocols/kde-appmenu.xml), as Qt does under any desktop
//! that offers it. The compositor keeps that address and calls nobody: it has no part in the bus.
//!
//! - **Who is told:** the one piece whose file says `app_menus = yes`, of the window in front
//!   alone (feed.rs), and with it whose window that is. An app gets nothing by the interface.
//! - **Who may say it:** a program in no sandbox (globals.rs). An app in one is not offered the
//!   interface until the owner has ruled on it (D184).
//! - **It is a claim.** Any program can name another's menus. Whoever reads them first asks the bus
//!   whether that connection is this client's.
//! - **Which counts:** the one given last for the surface, before or after it became a window. Qt
//!   gives one, takes it back and gives another while its window opens. It ends when the object
//!   that gave it goes, unless another has given one since.
//! - **Bounds:** one address for each surface, of a form the bus knows and of at most `LONGEST`
//!   bytes for each part; any other is none.
//!
//! **An item is chosen** in the bar or in the launcher, and runs in the app as if it had been chosen
//! there. The piece says so (`Say`), and is told when its word to the app may go, which goes over
//! the bus. In this order:
//!
//! 1. The person's last press went to that piece and gave nothing yet (`Presses::take`), and the
//!    window is the one in front, of an app that answers. Else it is refused.
//! 2. The shell's menu and the launcher's panel go, and the window has the keyboard.
//! 3. The press counts as one in that app (`Presses::hand`): it is given what is copied, and what
//!    it opens comes forward.
//! 4. The app answers a ping that was sent after all that, so it has read it. The keyboard comes by
//!    one connection and the item by another: without this the item could come first, and Paste
//!    find no field.
//! 5. The window has the keyboard still, and the piece is told `now`. If the answer takes longer
//!    than `WITHIN` it is told `refused`: what runs long after the press is a surprise.

use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

use smithay::{
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::{
            Client, DataInit, DisplayHandle, New, Resource, Weak,
            backend::{ClientId, ObjectId},
            protocol::wl_surface::WlSurface,
        },
    },
    wayland::{Dispatch2, GlobalDispatch2, compositor::with_states},
};

use crate::{
    clients,
    state::{ClientState, Comp, client_id, win_id},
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
/// How long an app has to answer once an item was chosen.
const WITHIN: Duration = Duration::from_secs(1);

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

/// `{"app_menu":"press","window":12,"n":5}`: the person chose an item of that window's menus.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Say {
    #[serde(rename = "app_menu")]
    _press: Word,
    window: u64,
    /// The piece's own number for it.
    n: u64,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Word {
    Press,
}

/// An item that was chosen, while its app has not answered.
pub struct Chosen {
    piece: usize,
    generation: u64,
    n: u64,
    window: WlSurface,
    client: ClientId,
    /// The ping that is waited for was sent for this. (Not while an earlier one is.)
    is_asked: bool,
    /// None once it has gone off.
    timer: Option<RegistrationToken>,
}

impl Comp {
    /// The person chose an item of a window's menus in piece `i`.
    pub fn app_menu_said(&mut self, i: usize, generation: u64, said: &Say) {
        self.app_menu_over(false);
        if let Err(why) = self.app_menu_begins(i, generation, said) {
            // (No louder, as a piece can say it as often as it likes.)
            tracing::debug!("shell process `{}`: an item of an app's menus is refused: {why}", self.shell[i].name());
            self.app_menu_tell(i, said.n, false);
        }
    }

    fn app_menu_begins(&mut self, i: usize, generation: u64, said: &Say) -> Result<(), &'static str> {
        let piece = self.shell[i].client.clone();
        if !piece.as_ref().is_some_and(|c| self.activation.presses.take(c)) {
            return Err("no press on the piece");
        }
        let surface = self.feed_focused().cloned().ok_or("no window is in front")?;
        let window = self.window_for_surface(&surface).filter(|w| win_id(w) == said.window).ok_or("another window is in front")?;
        let client = client_id(&window).filter(|c| !self.client_stuck(c)).ok_or("the app does not answer")?;
        if let Some(root) = self.client_grab.as_ref().filter(|g| piece.as_ref() == Some(&g.client)).and_then(|g| g.popup_root.clone()) {
            self.end_menus_of(&root);
        }
        self.launcher_close("an item of an app's menus was chosen");
        if !self.app_menu_reaches(&surface) {
            self.focus_in_place(&window);
        }
        if !self.app_menu_reaches(&surface) {
            return Err("something else keeps the keyboard");
        }
        self.copy_again(&client);
        self.activation.presses.hand(client.clone(), Instant::now(), crate::launched::step_now());
        let timer = Timer::from_duration(WITHIN);
        let timer = self
            .handle
            .insert_source(timer, |_, _, state| {
                if let Some(c) = &mut state.app_menu {
                    c.timer = None;
                }
                state.app_menu_over(false);
                TimeoutAction::Drop
            })
            .map_err(|_| "its timer cannot be set")?;
        self.app_menu = Some(Chosen { piece: i, generation, n: said.n, window: surface, client, is_asked: false, timer: Some(timer) });
        self.app_menu_asks();
        Ok(())
    }

    /// Whether what the person types goes to this window.
    fn app_menu_reaches(&self, window: &WlSurface) -> bool {
        let focus = self.seat.get_keyboard().and_then(|k| k.current_focus());
        focus.and_then(|f| self.window_of(&f)).is_some_and(|w| w.toplevel().is_some_and(|t| t.wl_surface() == window))
    }

    /// Asks the app, unless an answer to an earlier ping is still to come.
    fn app_menu_asks(&mut self) {
        let Some((client, window)) = self.app_menu.as_ref().map(|c| (c.client.clone(), c.window.clone())) else { return };
        let Some(shell) = self.window_for_surface(&window).and_then(|w| Some(Rc::new(w.toplevel()?.client()))) else { return };
        let is_asked = self.ping_now(client, shell);
        if let Some(c) = &mut self.app_menu {
            c.is_asked = is_asked;
        }
    }

    /// The client answered a ping.
    pub fn app_menu_answered(&mut self, client: &ClientId) {
        match self.app_menu.as_ref().filter(|c| c.client == *client).map(|c| c.is_asked) {
            Some(true) => {
                let has_keyboard = self.app_menu.as_ref().is_some_and(|c| self.app_menu_reaches(&c.window));
                self.app_menu_over(has_keyboard);
            }
            Some(false) => self.app_menu_asks(),
            None => {}
        }
    }

    /// What was chosen may run now, or does not.
    fn app_menu_over(&mut self, may_run: bool) {
        let Some(c) = self.app_menu.take() else { return };
        if let Some(t) = c.timer {
            self.handle.remove(t);
        }
        if self.feed_stands(c.piece, c.generation) {
            self.app_menu_tell(c.piece, c.n, may_run);
        }
    }

    fn app_menu_tell(&mut self, i: usize, n: u64, may_run: bool) {
        self.feed_event(i, &serde_json::json!({"app_menu": if may_run { "now" } else { "refused" }, "n": n}));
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
