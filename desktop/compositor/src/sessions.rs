//! `xdg-session-management` v1: an app names its windows, and one opened again
//! by its name is where it was (T423, T426;
//! kit/docs/proposals/restoring-apps.md, "The window's name"). What is kept, and
//! how much of it, is places.rs's; the file is record.rs's.
//!
//! - **Whose a session is** is never the app's own word: its sandbox's id, or its
//!   unit's (awake.rs). An app that asks for another's session gets a new one, as
//!   for one that nobody knows, and cannot tell the two apart. Of an app that its
//!   sandbox gave no id nothing is kept.
//! - **A session's id** is one that nobody can guess (foreign.rs, `new_handle`),
//!   and is in no log.
//! - **Before the record is read** nobody can say whether an id is known. An app that
//!   names one then keeps it, and is answered once that is known, or after `LATE`
//!   (restore.rs) as if it was not; a window that it restores has its first configure
//!   with that. What it does meanwhile counts, but for what it has forgotten: that may
//!   be in the record still.
//! - **One window by a name.** A name that an open window has is refused
//!   (`name_in_use`), and so is adding one that is known: an app restores by
//!   name, and adds what is new. A window can be restored until its first
//!   commit. (That one is given the name it has already is no error: nothing
//!   changes.) Its name is free again as it goes, or as its session object does:
//!   what is kept is then where it was at that moment, whatever becomes of it.
//! - **A session in use** has every window that was added to it, and so what the
//!   app holds of one does nothing once its session has ended or was taken over.
//!   Its list has no bound of its own: each is a window that exists, which costs
//!   more by itself.
//! - **Restored:** with its first configure, a window is offered the size it
//!   had, in the bounds that it sets itself, and its mode. What it then draws is
//!   taken as it is, and stands where it was, at the same proportion of the room
//!   if that is another now (scale.rs, `keep_proportion`). It counts as put
//!   there by the person, but for one thing: until they move it, a change of the
//!   room places it again from what was kept, since at a sign-in the shell's bar
//!   may come after the first window.
//! - **Hidden and shown again** by its app, a window with a name comes back in the
//!   same way.
//! - **A dialog** neither has a place kept nor takes one: it goes over its
//!   window (dialogs.rs).
//! - **Kept anew** at most every `EVERY` while something changes, once more
//!   after the last change, as a window goes, and as the session ends
//!   (restore.rs, which has the windows that come back; both are one file).
//!   Nothing happens on a desktop where nothing changes. If the timer for it
//!   cannot be made, the log says so and the next turn tries again. (No check can
//!   make that happen.)
//! - **Past a limit** nothing is kept, and the app is not told: a name that is
//!   too long, a window for which there is no room (places.rs), and one session
//!   too many in use (`places::SESSIONS`), which is told an id like any new one.

use std::{cell::RefCell, collections::HashMap, sync::atomic::Ordering, time::Duration};

use smithay::{
    desktop::Window,
    reexports::{
        calloop::timer::{TimeoutAction, Timer},
        wayland_protocols::xdg::shell::server::xdg_toplevel::XdgToplevel,
        wayland_server::{
            Client, DataInit, DisplayHandle, New, Resource, WEnum,
            backend::{ClientId, GlobalId},
        },
    },
    utils::{Logical, Rectangle, Size},
    wayland::{Dispatch2, GlobalDispatch2, shell::xdg::ToplevelSurface},
};

use crate::{
    awake,
    entries::Name,
    foreign::{is_handle, new_handle},
    mode::{Ask, Mode, mode_of},
    places::{self, Known, Owner, Place, Places, Screen},
    restore::LATE,
    state::{ClientState, Comp, WinData},
};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use smithay::reexports::wayland_protocols::xdg::shell::server::*;
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;
    pub mod __interfaces {
        use smithay::reexports::wayland_protocols::xdg::shell::server::__interfaces::*;
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/xdg-session-management-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/xdg-session-management-v1.xml");
}
use proto::{
    xdg_session_manager_v1::{self as mgr, XdgSessionManagerV1},
    xdg_session_v1::{self as ses, XdgSessionV1},
    xdg_toplevel_session_v1::{self as top, XdgToplevelSessionV1},
};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/xdg-session-management-v1.xml");

/// The time between two writes at the least.
const EVERY: Duration = Duration::from_secs(2);

/// A session that an app has in use.
struct Live {
    app: Owner,
    client: ClientId,
    object: XdgSessionV1,
    windows: HashMap<String, ToplevelSurface>,
    /// It was known as the app came.
    is_known: bool,
    /// The app was not told yet whether it was.
    waits: bool,
}

/// Whether the places of the last sessions are here.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    Awaited,
    /// They are awaited no more, and may come yet.
    Late,
    /// They are, or there are none.
    Over,
}

pub struct Sessions {
    live: HashMap<String, Live>,
    places: Places,
    screen: Screen,
    /// `EVERY`, or the check's (main.rs).
    pub every: Duration,
    /// A window or a name changed since this was last looked at.
    is_changed: bool,
    /// A write is due: its timer runs.
    is_due: bool,
    reading: Reading,
    are_waiting: bool,
    /// Windows whose first configure waits for the places.
    held: Vec<ToplevelSurface>,
    _manager: GlobalId,
}

/// What a window has of its session (`WinData`).
#[derive(Default)]
pub struct InSession {
    named: Option<Named>,
    /// Its place, until its first configure, and who is told of it: nobody as it
    /// is shown again after it was hidden.
    returning: Option<(Place, Option<XdgToplevelSessionV1>)>,
    /// It stands where it was kept, and nobody has moved it since.
    pub is_returned: bool,
    has_committed: bool,
    /// Its size and mode at its last commit with a picture.
    noted: Option<(Size<i32, Logical>, Mode)>,
    /// The app that it is of, as it was shown (restore.rs).
    pub app: Option<String>,
    /// The name it had, once its app has let go of that.
    had: Option<Name>,
    /// Its app gave that name to another window, which takes its place (uncovered.rs).
    pub is_replaced: bool,
    /// Its place in the last session's order, until the person uses it.
    pub rank: Option<usize>,
    /// When the person asked for it to be closed.
    pub closed: Option<Duration>,
    /// A person has seen it (restore.rs, `note_seen`).
    pub is_seen: bool,
    /// It came back by itself, by the last session's record.
    pub is_brought: bool,
}

impl InSession {
    /// The name that it has, or had.
    pub fn last_name(&self) -> Option<Name> {
        self.named.as_ref().map(Named::name).or_else(|| self.had.clone())
    }

    /// Its size at its last commit with a picture.
    pub fn size(&self) -> Option<Size<i32, Logical>> {
        self.noted.map(|(size, _)| size)
    }
}

struct Named {
    session: String,
    name: String,
    /// It has opened, and its place was not kept since.
    is_new: bool,
    /// The name that it is to be restored by, until that is known.
    asked: Option<String>,
    object: XdgToplevelSessionV1,
}

impl Named {
    fn name(&self) -> Name {
        Name { session: self.session.clone(), name: self.name.clone() }
    }
}

/// The user data of the protocol's objects. A session's id; None: nothing is
/// kept of it.
pub struct Manager;
pub struct Session(Option<String>);
pub struct Toplevel(Option<ToplevelSurface>);

pub fn with<T>(w: &Window, f: impl FnOnce(&mut InSession) -> T) -> Option<T> {
    w.user_data().get::<RefCell<WinData>>().map(|d| f(&mut d.borrow_mut().session))
}

/// What its app calls it.
pub fn name_of(w: &Window) -> Option<Name> {
    with(w, |s| s.named.as_ref().map(Named::name)).flatten()
}

/// None: nobody that anything could be kept for.
fn owner_of(client: &Client) -> Option<Owner> {
    let data = client.get_data::<ClientState>()?;
    let id = awake::id_of(data).map(str::to_string);
    (id.is_some() || data.app.is_none()).then_some(Owner(id))
}

pub fn rect_of(r: Rectangle<i32, Logical>) -> places::Rect {
    [r.loc.x, r.loc.y, r.size.w, r.size.h]
}

pub fn rect_from([x, y, w, h]: places::Rect) -> Rectangle<i32, Logical> {
    Rectangle::new((x, y).into(), (w, h).into())
}

impl Sessions {
    pub fn new(dh: &DisplayHandle) -> Self {
        Self {
            live: HashMap::new(),
            places: Places::default(),
            screen: Screen::default(),
            every: EVERY,
            is_changed: false,
            is_due: false,
            reading: Reading::Over,
            are_waiting: false,
            held: Vec::new(),
            _manager: dh.create_global::<Comp, XdgSessionManagerV1, _>(1, Manager),
        }
    }

    /// `has_record`: places will be read (`places_read`).
    pub fn start(&mut self, screen: Screen, has_record: bool) {
        self.screen = screen;
        if has_record {
            self.reading = Reading::Awaited;
        }
    }

    /// The places that the record had. Those of now are newer.
    pub fn places_read(&mut self, places: Places) {
        self.reading = Reading::Over;
        for (id, l) in &mut self.live {
            l.is_known |= places.knows(&l.app, id);
        }
        let now = std::mem::replace(&mut self.places, places);
        for k in now.all() {
            self.places.put(k.clone(), true, |_| false);
        }
        self.is_changed = true;
    }

    /// Whether a window of that name is there, shown or not.
    pub fn has_window(&self, session: &str, name: &str) -> bool {
        self.live.get(session).is_some_and(|l| l.windows.contains_key(name))
    }

    /// Whether an app's session was known before the program came that has it in use, or if
    /// nobody has, whether it is.
    pub fn was_known(&self, app: &str, session: &str) -> bool {
        let app = Owner(Some(app.into()));
        self.live.get(session).map_or_else(|| self.places.knows(&app, session), |l| l.app == app && l.is_known)
    }

    pub fn places(&self) -> &Places {
        &self.places
    }

    /// Something of what is written changed.
    pub fn changed(&mut self) {
        self.is_changed = true;
    }

    fn knows(&self, app: &Owner, session: &str) -> bool {
        self.live.get(session).is_some_and(|l| l.app == *app) || self.places.knows(app, session)
    }

    /// The session that an object stands for, unless another took it over.
    fn of(&self, object: &XdgSessionV1, id: Option<&String>) -> Option<&Live> {
        self.live.get(id?).filter(|l| l.object == *object)
    }

    /// For the check (control.rs, `places`).
    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "places": self.places.all(),
            "sessions": self.live.len(),
            "windows": self.live.values().map(|l| l.windows.len()).sum::<usize>(),
            "due": self.is_due || self.is_changed,
            "held": self.held.len(),
        })
    }
}

impl Comp {
    /// Where a window is, to be kept; None: it is not shown, or is a dialog.
    pub fn place_now(&self, w: &Window) -> Option<Place> {
        let at = self.space.element_location(w)?;
        if crate::dialogs::parent_of(w).is_some() {
            return None;
        }
        let (mode, room) = (mode_of(w), self.usable_rect(self.window_screen(w)));
        let is_empty = |s: Size<i32, Logical>| s.w <= 0 || s.h <= 0;
        // (As it goes it may have no picture any more, and so no size.)
        let size = Some(crate::shape::geometry(w).size).filter(|s| !is_empty(*s)).or_else(|| with(w, |s| s.noted).flatten().map(|(size, _)| size))?;
        let home = match mode {
            Mode::Normal => Some(crate::scale::home_of(w, Rectangle::new(at, size), room)),
            _ => crate::scale::home_in_mode(w),
        }
        .filter(|h| !is_empty(h.rect.size));
        Some(Place {
            rect: home.map(|h| rect_of(h.rect)),
            room: rect_of(home.map_or(room, |h| h.area)),
            is_maximized: matches!(mode, Mode::Maximized | Mode::Fullscreen { back_maximized: true }),
            is_fullscreen: matches!(mode, Mode::Fullscreen { .. }),
            screen: self.sessions.screen.clone(),
        })
    }

    /// Its place is kept as it is now, if it has a name in a session in use.
    /// `is_last`: it is about to go, or its session.
    fn place_kept(&mut self, w: &Window, is_last: bool) {
        let Some((session, name)) = with(w, |s| s.named.as_ref().map(|n| (n.session.clone(), n.name.clone()))).flatten() else { return };
        let Some(place) = self.place_now(w) else { return };
        let is_new = with(w, |s| s.named.as_mut().is_some_and(|n| std::mem::take(&mut n.is_new))) == Some(true);
        let Sessions { live, places, .. } = &mut self.sessions;
        let Some(app) = live.get(&session).map(|l| l.app.clone()) else { return };
        let is_open = |k: &Known| live.get(&k.session).is_some_and(|l| l.app == k.app && l.windows.contains_key(&k.name));
        places.put(Known { app, session, name, used: 0, place }, is_last || is_new, is_open);
    }

    fn places_kept<'a>(&mut self, windows: impl Iterator<Item = &'a ToplevelSurface>, is_last: bool) {
        for t in windows {
            if let Some(w) = self.window_for_surface(t.wl_surface()) {
                self.place_kept(&w, is_last);
            }
        }
    }

    /// The places of all that are open are as they are now.
    pub fn places_noted(&mut self, is_last: bool) {
        let open: Vec<ToplevelSurface> = self.sessions.live.values().flat_map(|l| l.windows.values().cloned()).collect();
        self.places_kept(open.iter(), is_last);
    }

    /// Whether the window's first configure waits for its session's answer.
    pub fn session_holds(&mut self, w: &Window) -> bool {
        let session = with(w, |s| s.named.as_ref().filter(|n| n.asked.is_some()).map(|n| n.session.clone())).flatten();
        let waits = session.is_some_and(|id| self.sessions.live.get(&id).is_some_and(|l| l.waits));
        if waits && let Some(tl) = w.toplevel().filter(|t| !self.sessions.held.contains(t)) {
            self.sessions.held.push(tl.clone());
        }
        waits
    }

    /// An app waits for its answer: for `LATE` at the most, from the first one that does.
    fn answers_wait(&mut self) {
        if std::mem::replace(&mut self.sessions.are_waiting, true) {
            return;
        }
        let late = |state: &mut Comp| {
            if state.sessions.reading == Reading::Awaited {
                tracing::warn!("where the windows were is not read yet: an app that asks is told that it is not known");
                state.sessions.reading = Reading::Late;
            }
        };
        let timer = self.handle.insert_source(Timer::from_duration(LATE / self.restore.speed.unwrap_or(1)), move |_, _, state| {
            late(state);
            TimeoutAction::Drop
        });
        if let Err(e) = timer {
            tracing::warn!("windows' places: no timer for the apps that wait: {e}");
            late(self);
        }
    }

    /// Whoever waited for its session is answered, and the windows that waited for that
    /// get their first configure.
    fn sessions_answered(&mut self) {
        let is_over = self.sessions.reading != Reading::Awaited && std::mem::take(&mut self.sessions.are_waiting);
        let waited: Vec<String> = if is_over { self.sessions.live.iter().filter(|(_, l)| l.waits).map(|(id, _)| id.clone()).collect() } else { Vec::new() };
        for id in waited {
            let Some(l) = self.sessions.live.get_mut(&id) else { continue };
            l.waits = false;
            if l.is_known {
                l.object.restored();
            } else {
                l.object.created(id.clone());
            }
            let (app, its) = (l.app.clone(), l.windows.clone());
            for (name, tl) in &its {
                let Some(w) = self.window_for_surface(tl.wl_surface()) else { continue };
                let Some((asked, object)) = with(&w, |s| s.named.as_mut().and_then(|n| Some((n.asked.take()?, n.object.clone())))).flatten() else { continue };
                let places = &mut self.sessions.places;
                // (It may have another name by now.)
                if places.get(&app, &id, name).is_none() {
                    places.rename(&app, &id, &asked, name);
                }
                let place = places.get(&app, &id, name).cloned();
                with(&w, |s| s.returning = place.map(|place| (place, Some(object))));
            }
        }
        // (Also those whose session has gone. One that is to wait on is held again.)
        for tl in std::mem::take(&mut self.sessions.held).iter().filter(|t| t.alive()) {
            crate::state::ensure_initial_configure(self, tl.wl_surface(), false);
        }
    }

    /// After each turn of the loop: a write is due once something changed.
    pub fn sessions_follow(&mut self) {
        self.sessions_answered();
        // (Both are asked, always.)
        let is_changed = self.space.take_changed() | std::mem::take(&mut self.sessions.is_changed);
        let s = &mut self.sessions;
        if !is_changed || s.is_due || !self.restore.is_kept() {
            return;
        }
        let timer = self.handle.insert_source(Timer::from_duration(s.every), |_, _, state| {
            state.sessions.is_due = false;
            state.restore.tries();
            TimeoutAction::Drop
        });
        match timer {
            Ok(_) => self.sessions.is_due = true,
            Err(e) => {
                tracing::warn!("windows' places: no timer to write them: {e}");
                self.sessions.is_changed = true;
            }
        }
    }

    /// At a window's own commit, with a picture or without.
    pub fn session_commit(&mut self, w: &Window, has_picture: bool) {
        let now = (crate::shape::geometry(w).size, mode_of(w));
        let is_changed = with(w, |s| {
            s.has_committed = true;
            has_picture && s.noted.replace(now) != Some(now) && s.named.is_some()
        });
        self.sessions.is_changed |= is_changed == Some(true);
    }

    /// Before a window's first configure: what it had, if it asked for it.
    pub fn session_returns(&mut self, w: &Window) {
        let Some((place, object)) = with(w, |s| s.returning.take()).flatten() else { return };
        let Some(tl) = w.toplevel().cloned() else { return };
        if crate::dialogs::parent_of(w).is_some() {
            return;
        }
        // (Of an object that is destroyed nobody is told.)
        if let Some(object) = object {
            object.restored();
        }
        let size = place.rect.map(|r| self.returns_home(w, rect_from(r), rect_from(place.room)));
        with(w, |s| s.is_returned = size.is_some());
        // A mode that it asked for itself since stands.
        if mode_of(w) == Mode::Normal {
            if place.is_maximized {
                self.mode_ask(&tl, Ask::Maximize);
            }
            if place.is_fullscreen {
                self.mode_ask(&tl, Ask::Fullscreen);
            }
        }
        if let Some(size) = size
            && mode_of(w) == Mode::Normal
        {
            crate::scale::ask_size(w, size, Size::default());
        }
    }

    /// A window is hidden or goes: its place is kept as it last was, and is the
    /// one it has as it is shown again. Before it leaves the list of those shown.
    pub fn session_window_leaves(&mut self, w: &Window) {
        self.place_kept(w, true);
        self.sessions.is_changed = true;
        if let Some(place) = self.place_now(w) {
            with(w, |s| s.returning = s.named.is_some().then_some((place, None)));
        }
    }

    /// The names of all windows of an app's session, shown or not, each by the last one that it
    /// had. (After another program of the app took the session over they are still there.)
    pub fn session_names<'a>(&'a self, app: &'a str, session: &'a str) -> impl Iterator<Item = String> + 'a {
        let is_its = move |w: &Window| {
            let client = w.toplevel().and_then(|t| t.wl_surface().client());
            client.as_ref().and_then(owner_of).is_some_and(|o| o.0.as_deref() == Some(app))
        };
        let all = self.windows().chain(&self.unmapped).filter(move |w| is_its(w));
        all.filter_map(move |w| with(w, |s| s.last_name()).flatten().filter(|n| n.session == session).map(|n| n.name))
    }

    /// A window's toplevel, or its session object, is gone: its name is free.
    pub fn session_window_gone(&mut self, w: &Window) {
        self.session_window_leaves(w);
        let named = with(w, |s| {
            s.had = s.last_name();
            (s.returning.take(), s.named.take()).1
        })
        .flatten();
        if let Some(Named { session, name, .. }) = named
            && let Some(live) = self.sessions.live.get_mut(&session)
        {
            live.windows.remove(&name);
        }
    }

    /// A window's session object is gone: the window stays as it is, its place is
    /// kept as it is now, and its name is free.
    fn window_unnamed(&mut self, toplevel: Option<&ToplevelSurface>, object: &XdgToplevelSessionV1) {
        let Some(w) = toplevel.and_then(|t| self.window_for_surface(t.wl_surface())) else { return };
        if with(&w, |s| s.named.as_ref().is_some_and(|n| n.object == *object)) == Some(true) {
            self.session_window_gone(&w);
        }
    }

    /// Nobody has the session in use any more: its windows stay as they are, and
    /// their places are kept as they are now, unless the session is forgotten.
    fn session_ends(&mut self, id: &str, is_forgotten: bool) -> Option<XdgSessionV1> {
        let its: Vec<ToplevelSurface> = self.sessions.live.get(id)?.windows.values().cloned().collect();
        if !is_forgotten {
            self.places_kept(its.iter(), true);
        }
        for w in its.iter().filter_map(|t| self.window_for_surface(t.wl_surface())) {
            with(&w, |s| {
                s.had = s.last_name().filter(|_| !is_forgotten);
                (s.named, s.returning) = (None, None);
            });
        }
        self.sessions.is_changed = true;
        self.sessions.live.remove(id).map(|l| l.object)
    }

    fn session_for(&mut self, client: &Client, asked: Option<String>, new: New<XdgSessionV1>, init: &mut DataInit<'_, Self>) -> Result<(), &'static str> {
        // One too many is told an id like any other, and nothing is kept: also
        // when it asks for one that is known, which nobody could use then.
        let others = |a: &Owner| self.sessions.live.iter().filter(|(id, l)| l.app == *a && Some(*id) != asked.as_ref()).count();
        let app = owner_of(client).filter(|a| others(a) < places::SESSIONS);
        // (Before the places are read it stays the id that it names, unless another app has
        // that in use.)
        let Sessions { live, reading, .. } = &self.sessions;
        let is_unread = |id: &String| *reading != Reading::Over && is_handle(id) && !live.contains_key(id);
        let known = asked.filter(|id| app.as_ref().is_some_and(|a| self.sessions.knows(a, id) || is_unread(id)));
        if let Some(id) = &known
            && self.sessions.live.get(id).is_some_and(|l| l.client == client.id())
        {
            init.init(new, Session(None));
            return Err("the session is in use on this connection");
        }
        let is_known = known.as_ref().zip(app.as_ref()).is_some_and(|(id, a)| self.sessions.knows(a, id));
        let waits = *reading == Reading::Awaited && known.as_ref().is_some_and(|id| live.get(id).is_none_or(|l| l.waits));
        let Some(id) = known.or_else(new_handle) else {
            init.init(new, Session(None));
            return Ok(());
        };
        let replaced = self.session_ends(&id, false);
        let object = init.init(new, Session(app.is_some().then(|| id.clone())));
        if let Some(old) = replaced {
            old.replaced();
        }
        if waits {
            self.answers_wait();
        } else if is_known {
            object.restored();
        } else {
            object.created(id.clone());
        }
        if let Some(app) = app {
            let is_known = is_known && !waits;
            self.sessions.live.insert(id, Live { app, client: client.id(), object, windows: HashMap::new(), is_known, waits });
        }
        Ok(())
    }

    /// `add_toplevel`, and `restore_toplevel` (`restores`). An error: the
    /// protocol's.
    fn window_named(
        &mut self, session: &XdgSessionV1, id: Option<&String>, toplevel: Option<&ToplevelSurface>, object: XdgToplevelSessionV1, name: String,
        restores: bool,
    ) -> Result<(), (ses::Error, &'static str)> {
        let Some(live) = self.sessions.of(session, id) else { return Ok(()) };
        let Some(w) = toplevel.and_then(|t| self.window_for_surface(t.wl_surface())) else { return Ok(()) };
        let (is_named, has_committed) = with(&w, |s| (s.named.is_some(), s.has_committed)).unwrap_or_default();
        if is_named {
            return Err((ses::Error::AlreadyAdded, "the toplevel is in a session already"));
        }
        if restores && has_committed {
            return Err((ses::Error::AlreadyMapped, "the toplevel has been committed already"));
        }
        let (app, session) = (live.app.clone(), id.cloned().unwrap_or_default());
        let asked = (restores && live.waits).then(|| name.clone());
        let known = self.sessions.places.get(&app, &session, &name).cloned();
        if live.windows.contains_key(&name) || (!restores && known.is_some()) {
            return Err((ses::Error::NameInUse, "the session has a toplevel of that name"));
        }
        if let (Some(tl), Some(live)) = (toplevel, self.sessions.live.get_mut(&session)) {
            live.windows.insert(name.clone(), tl.clone());
        }
        if let Some(client) = toplevel.and_then(|t| t.wl_surface().client()).as_ref().and_then(|c| c.get_data::<ClientState>()) {
            client.has_named.store(true, Ordering::Relaxed);
        }
        let client = |w: &Window| w.toplevel().and_then(|t| t.wl_surface().client());
        for other in self.windows().chain(&self.unmapped).filter(|other| client(other) == client(&w)) {
            with(other, |s| s.is_replaced |= s.had.as_ref().is_some_and(|had| had.session == session && had.name == name));
        }
        self.name_had_no_more(&session, Some(&name));
        with(&w, |s| {
            s.is_replaced = false;
            s.returning = known.map(|place| (place, Some(object.clone())));
            s.named = Some(Named { session, name, is_new: true, asked, object });
        });
        self.sessions.is_changed = true;
        Ok(())
    }

    fn window_renamed(&mut self, toplevel: Option<&ToplevelSurface>, object: &XdgToplevelSessionV1, name: String) -> Option<XdgSessionV1> {
        let w = toplevel.and_then(|t| self.window_for_surface(t.wl_surface()))?;
        let (session, old) = with(&w, |s| s.named.as_ref().filter(|n| n.object == *object).map(|n| (n.session.clone(), n.name.clone()))).flatten()?;
        if old == name {
            return None;
        }
        let Sessions { live, places, is_changed, .. } = &mut self.sessions;
        let live = live.get_mut(&session).filter(|l| l.windows.get(&old) == toplevel)?;
        if live.windows.contains_key(&name) || places.get(&live.app, &session, &name).is_some() {
            return Some(live.object.clone());
        }
        places.rename(&live.app, &session, &old, &name);
        if let Some(tl) = live.windows.remove(&old) {
            live.windows.insert(name.clone(), tl);
        }
        *is_changed = true;
        if let Some(app) = &live.app.0 {
            self.restore.renames(app, &session, &old, &name);
        }
        with(&w, |s| {
            if let Some(n) = &mut s.named {
                n.name.clone_from(&name);
            }
        });
        self.name_had_no_more(&session, Some(&name));
        None
    }

    fn window_forgotten(&mut self, session: &XdgSessionV1, id: Option<&String>, name: &str) {
        let Some((app, tl)) = self.sessions.of(session, id).map(|l| (l.app.clone(), l.windows.get(name).cloned())) else { return };
        let session = id.cloned().unwrap_or_default();
        if let Some(w) = tl.and_then(|t| self.window_for_surface(t.wl_surface())) {
            with(&w, |s| (s.named, s.returning, s.had) = (None, None, None));
        }
        if let Some(live) = self.sessions.live.get_mut(&session) {
            live.windows.remove(name);
        }
        self.name_had_no_more(&session, Some(name));
        self.sessions.places.forget(&app, &session, name);
        self.entries_forget(&app, &session, Some(name));
    }

    fn session_forgotten(&mut self, session: &XdgSessionV1, id: Option<&String>) {
        let (Some(app), Some(id)) = (self.sessions.of(session, id).map(|l| l.app.clone()), id) else { return };
        self.session_ends(id, true);
        self.name_had_no_more(id, None);
        self.sessions.places.forget_session(&app, id);
        self.entries_forget(&app, id, None);
    }

    /// A name that is forgotten, or that another window has now, is not that of a
    /// window that had it before (`None`: all names of the session).
    fn name_had_no_more(&self, session: &str, name: Option<&str>) {
        for w in self.windows().chain(&self.unmapped) {
            with(w, |s| s.had.take_if(|had| had.session == session && name.is_none_or(|name| had.name == name)));
        }
    }

    fn entries_forget(&mut self, app: &Owner, session: &str, name: Option<&str>) {
        self.sessions.is_changed = true;
        if let Some(app) = &app.0 {
            self.restore_forgets(app, session, name);
        }
    }
}

impl GlobalDispatch2<XdgSessionManagerV1, Comp> for Manager {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<XdgSessionManagerV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, Manager);
    }
}

impl Dispatch2<XdgSessionManagerV1, Comp> for Manager {
    fn request(
        &self, state: &mut Comp, client: &Client, res: &XdgSessionManagerV1, req: mgr::Request, _: &DisplayHandle,
        init: &mut DataInit<'_, Comp>,
    ) {
        let mgr::Request::GetSession { id, reason, session_id } = req else { return };
        // The reason changes nothing: what comes back is in our record.
        if !matches!(reason, WEnum::Value(_)) {
            init.init(id, Session(None));
            res.post_error(mgr::Error::InvalidReason, "no such reason");
            return;
        }
        if let Err(why) = state.session_for(client, session_id, id, init) {
            res.post_error(mgr::Error::InUse, why);
        }
    }
}

impl Dispatch2<XdgSessionV1, Comp> for Session {
    fn request(
        &self, state: &mut Comp, _: &Client, res: &XdgSessionV1, req: ses::Request, _: &DisplayHandle, init: &mut DataInit<'_, Comp>,
    ) {
        let (id, toplevel, name, restores) = match req {
            ses::Request::AddToplevel { id, toplevel, name } => (id, toplevel, name, false),
            ses::Request::RestoreToplevel { id, toplevel, name } => (id, toplevel, name, true),
            ses::Request::RemoveToplevel { name } => return state.window_forgotten(res, self.0.as_ref(), &name),
            ses::Request::Remove => return state.session_forgotten(res, self.0.as_ref()),
            // (Destroy: `destroyed` below.)
            _ => return,
        };
        let toplevel = toplevel_of(state, &toplevel);
        let object = init.init(id, Toplevel(toplevel.clone()));
        if let Err((error, why)) = state.window_named(res, self.0.as_ref(), toplevel.as_ref(), object, name, restores) {
            res.post_error(error, why);
        }
    }

    fn destroyed(&self, state: &mut Comp, _: ClientId, res: &XdgSessionV1) {
        if let Some(id) = &self.0
            && state.sessions.of(res, Some(id)).is_some()
        {
            state.session_ends(id, false);
        }
    }
}

fn toplevel_of(state: &Comp, toplevel: &XdgToplevel) -> Option<ToplevelSurface> {
    state.xdg_shell_state.get_toplevel(toplevel).filter(ToplevelSurface::alive)
}

impl Dispatch2<XdgToplevelSessionV1, Comp> for Toplevel {
    fn request(
        &self, state: &mut Comp, _: &Client, res: &XdgToplevelSessionV1, req: top::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>,
    ) {
        let top::Request::Rename { name } = req else { return };
        if let Some(session) = state.window_renamed(self.0.as_ref(), res, name) {
            session.post_error(ses::Error::NameInUse, "the session has a toplevel of that name");
        }
    }

    fn destroyed(&self, state: &mut Comp, _: ClientId, res: &XdgToplevelSessionV1) {
        state.window_unnamed(self.0.as_ref(), res);
    }
}
