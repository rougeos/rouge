//! Where an app's menus are (T741; kit/docs/proposals/app-commands-on-the-desktop.md).
//!
//! An app says which object on the session bus has a window's menus, by KDE's
//! `org_kde_kwin_appmenu_manager` (protocols/kde-appmenu.xml), as Qt does under any desktop
//! that offers it. The compositor keeps that address and calls nobody: it has no part in the bus.
//!
//! - **Who is told:** the one piece whose file says `app_menus = yes`, of the window in front
//!   alone (feed.rs), and with it whose window that is. An app gets nothing by the interface.
//! - **Who may say it:** every client (globals.rs; D489), and only of its own surfaces: a request
//!   can name no other client's object.
//! - **It is a claim.** Any program can name another's menus. Whoever reads them first asks the bus
//!   whether that connection is this client's (desktop/system/menus, whose.rs).
//! - **Which counts:** the one given last for the surface, before or after it became a window. Qt
//!   gives one, takes it back and gives another while its window opens. One of no form that the bus
//!   knows is none, and the one before it counts no more either. It ends when the object that gave
//!   it goes, unless another has given one since.
//! - **Bounds,** as what an app in a sandbox says is not trusted: one address for each surface, of a
//!   form the bus knows and of at most `LONGEST` bytes for each part, any other is none; `OBJECTS`
//!   objects at once for each connection, and one more does nothing; and an address that changes
//!   again and again is told as a title that does (feed.rs, `feed_titled`).
//!
//! **An item is chosen** in the bar or in the launcher, and runs in the app as if it had been chosen
//! there. The piece says so (`Say`), and is told when its word to the app may go, which goes over
//! the bus. In this order:
//!
//! 1. No other item waits for its app. The person's last press went to that piece and gave nothing
//!    yet (`Presses::take`), and the window is the one in front, of an app that answers and is not
//!    the piece itself. Else it is refused, and an item that waits goes on.
//! 2. The shell's menu and the launcher's panel go, and the window has the keyboard. The app is
//!    offered what is copied again, if it asked too early.
//! 3. The app answers a ping that was sent after all that, so it has read it. The keyboard comes by
//!    one connection and the item by another: without this the item could come first, and Paste
//!    find no field.
//! 4. The press counts as one in that app (`Presses::hand`), so it is given what is copied, and
//!    what it opens comes forward. The piece is told `now`.
//!
//! Until then it is `refused`, and nothing of it is left, as soon as the keyboard leaves the window
//! (also if it comes back), the window goes, the screen is locked, or `WITHIN` has passed: what
//! runs long after the press is a surprise.
//!
//! **A row of a declared menu** (T2542; chord.rs) says its shortcut with the item (`keys`). It goes by
//! the same steps, and where the item would be `now` we press the keys in that window ourselves: the
//! piece says nothing to any app. Refused also for a chord that the desktop does not press, and while
//! the window is a dialog of its app or one holds it.

use std::{
    cell::RefCell,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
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
    chord::Chord,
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
/// The objects that give an address which one connection has at once: a window has one, and a
/// second for a moment. (All of an app's objects and connections are limited together, whatever
/// their kind: shares.rs, clients.rs.)
const OBJECTS: usize = 256;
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

/// What an object does to the surface's address.
enum Does {
    /// It gives this one, or none, whoever gave the one before.
    Gives(Option<Menus>),
    /// It goes, and with it what it gave.
    Goes,
}

/// Whether another address counts since.
fn does(given: &mut Option<(ObjectId, Menus)>, by: &ObjectId, does: Does) -> bool {
    let before = given.as_ref().map(|(_, m)| m.clone());
    match does {
        Does::Gives(menus) => *given = menus.map(|m| (by.clone(), m)),
        Does::Goes => _ = given.take_if(|(o, _)| o == by),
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

/// `{"app_menu":"press","window":12,"n":5}`: the person chose an item of that window's menus. With
/// `"keys":["Control","T"]` it is a declared one, and we press those.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Say {
    #[serde(rename = "app_menu")]
    _press: Word,
    window: u64,
    /// The piece's own number for it.
    n: u64,
    keys: Option<Vec<String>>,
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
    /// What we press for it, for a declared row.
    chord: Option<Chord>,
    /// The number of the press that chose it (`Presses::number`).
    press: u64,
    /// It is refused from then on, also if the loop was held up and the answer is read first.
    until: Instant,
    /// The ping that is waited for was sent for this. (Not while an earlier one is.)
    is_asked: bool,
    /// None once it has gone off.
    timer: Option<RegistrationToken>,
}

impl Comp {
    /// The person chose an item of a window's menus in piece `i`.
    pub fn app_menu_said(&mut self, i: usize, generation: u64, said: &Say) {
        if let Err(why) = self.app_menu_begins(i, generation, said) {
            // (No louder, as a piece can say it as often as it likes.)
            tracing::debug!("shell process `{}`: an item of an app's menus is refused: {why}", self.shell[i].name());
            self.app_menu_tell(i, said.n, false);
        }
    }

    fn app_menu_begins(&mut self, i: usize, generation: u64, said: &Say) -> Result<(), &'static str> {
        if self.app_menu.is_some() {
            return Err("another waits for its app");
        }
        let piece = self.shell[i].client.clone();
        if !piece.as_ref().is_some_and(|c| self.activation.presses.take(c)) {
            return Err("no press on the piece");
        }
        let press = self.activation.presses.number();
        let surface = self.feed_focused().cloned().ok_or("no window is in front")?;
        let window = self.window_for_surface(&surface).filter(|w| win_id(w) == said.window).ok_or("another window is in front")?;
        // (The piece's own window: the press it is given would be one more on the piece.)
        let client = client_id(&window).filter(|c| piece.as_ref() != Some(c)).ok_or("the window is the piece's own")?;
        if self.out_of_reach(&client) {
            return Err("the app does not answer");
        }
        let chord = match &said.keys {
            Some(keys) => Some(Chord::new(keys).ok_or("a shortcut that the desktop does not press")?),
            None => None,
        };
        if chord.is_some() && self.takes_no_chord(&window) {
            return Err("the window is a dialog");
        }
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
        let until = Instant::now() + WITHIN;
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
        self.copy_again(&client);
        self.app_menu = Some(Chosen { piece: i, generation, n: said.n, window: surface, client, chord, press, until, is_asked: false, timer: Some(timer) });
        self.app_menu_asks();
        Ok(())
    }

    /// Whether what the person types goes to this window.
    fn app_menu_reaches(&self, window: &WlSurface) -> bool {
        self.app_menu_is_in(window, self.seat.get_keyboard().and_then(|k| k.current_focus()).as_ref())
    }

    fn app_menu_is_in(&self, window: &WlSurface, surface: Option<&WlSurface>) -> bool {
        surface.and_then(|s| self.window_of(s)).is_some_and(|w| w.toplevel().is_some_and(|t| t.wl_surface() == window))
    }

    /// The keyboard went there. Away from the window an item waits for, that one is over: when it
    /// comes back, the app has not read so.
    pub fn app_menu_keyboard(&mut self, focused: Option<&WlSurface>) {
        if self.app_menu.as_ref().is_some_and(|c| !self.app_menu_is_in(&c.window, focused)) {
            self.app_menu_over(false);
        }
    }

    /// That window is no longer shown.
    pub fn app_menu_window_gone(&mut self, surface: &WlSurface) {
        if self.app_menu.as_ref().is_some_and(|c| c.window == *surface) {
            self.app_menu_over(false);
        }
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
                let now = Instant::now();
                let may_run = self.app_menu.as_ref().is_some_and(|c| now < c.until && self.app_menu_reaches(&c.window));
                self.app_menu_over(may_run);
            }
            Some(false) => self.app_menu_asks(),
            None => {}
        }
    }

    /// What was chosen may run now, or does not.
    pub fn app_menu_over(&mut self, may_run: bool) {
        let Some(c) = self.app_menu.take() else { return };
        if let Some(t) = c.timer {
            self.handle.remove(t);
        }
        if self.feed_stands(c.piece, c.generation) {
            // (Looked at again: a dialog may have come since.)
            let is_dialog = || self.window_for_surface(&c.window).is_none_or(|w| self.takes_no_chord(&w));
            let may_run = may_run && (c.chord.is_none() || !is_dialog() && !self.input_is_taken());
            let may_run = may_run && c.chord.as_ref().is_none_or(|chord| self.chord_press(&c.window, chord));
            if may_run {
                self.activation.presses.hand(c.client, c.press, Instant::now(), crate::launched::step_now());
            }
            self.app_menu_tell(c.piece, c.n, may_run);
        }
    }

    fn app_menu_tell(&mut self, i: usize, n: u64, may_run: bool) {
        self.feed_event(i, &serde_json::json!({"app_menu": if may_run { "now" } else { "refused" }, "n": n}));
    }
}

pub struct Manager;

/// What has the address of this surface's menus. None: one past `OBJECTS`, which does nothing.
pub struct Object(Option<Counted>);

struct Counted {
    surface: Weak<WlSurface>,
    /// Its connection's count of these.
    count: Arc<AtomicUsize>,
}

pub fn offer(dh: &DisplayHandle) {
    dh.create_global::<Comp, OrgKdeKwinAppmenuManager, _>(2, Manager);
}

impl Object {
    fn does(&self, state: &mut Comp, by: &ObjectId, what: Does) {
        // (Of a surface that has gone nothing is kept.)
        let Some(Ok(surface)) = self.0.as_ref().map(|c| c.surface.upgrade()) else { return };
        let is_another = with_states(&surface, |s| {
            s.data_map.insert_if_missing(Given::default);
            does(&mut s.data_map.get::<Given>().unwrap().borrow_mut(), by, what)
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
        &self, _: &mut Comp, client: &Client, _: &OrgKdeKwinAppmenuManager, req: manager::Request, _: &DisplayHandle, init: &mut DataInit<'_, Comp>,
    ) {
        if let manager::Request::Create { id, surface } = req {
            let count = client.get_data::<ClientState>().map(|d| d.menu_objects.clone());
            // (One thread alone answers a client, so nothing counts between the two.)
            let counted = count.filter(|count| count.load(Ordering::Relaxed) < OBJECTS);
            if let Some(count) = &counted {
                count.fetch_add(1, Ordering::Relaxed);
            }
            init.init(id, Object(counted.map(|count| Counted { surface: surface.downgrade(), count })));
        }
    }
}

impl Dispatch2<OrgKdeKwinAppmenu, Comp> for Object {
    fn request(&self, state: &mut Comp, _: &Client, object: &OrgKdeKwinAppmenu, req: menus::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        if let menus::Request::SetAddress { service_name, object_path } = req {
            self.does(state, &object.id(), Does::Gives(Menus::new(service_name, object_path)));
        }
    }

    /// By its request, or with its client.
    fn destroyed(&self, state: &mut Comp, _: ClientId, object: &OrgKdeKwinAppmenu) {
        self.does(state, &object.id(), Does::Goes);
        if let Some(c) = &self.0 {
            c.count.fetch_sub(1, Ordering::Relaxed);
        }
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
