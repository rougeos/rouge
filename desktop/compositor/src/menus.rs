//! Menus, which are popups: their parents, where they are kept, the grab that gives one the
//! keyboard and the pointer, and the end of that grab (a drag begun from inside one too).
//!
//! How a popup is kept on the screen follows Smithay's `smallvil` example (MIT, Copyright (c) 2017
//! Victor Berger and Smithay contributors), as state.rs, where this came from, says.

use std::time::{Duration, Instant};

use smithay::{
    desktop::{PopupKind, PopupManager, Window, WindowSurfaceType, find_popup_root_surface, get_popup_toplevel_coords, layer_map_for_output},
    input::Seat,
    input::pointer::Focus,
    reexports::wayland_protocols::xdg::shell::server::xdg_wm_base,
    reexports::wayland_server::Resource,
    reexports::wayland_server::backend::ClientId,
    reexports::wayland_server::protocol::wl_data_source::WlDataSource,
    reexports::wayland_server::protocol::wl_seat::WlSeat,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{IsAlive, Logical, Point, Rectangle, Serial},
    wayland::compositor::{get_role, with_states},
    wayland::shell::xdg::{PopupSurface, XDG_POPUP_ROLE, XdgPopupSurfaceData},
};

use crate::{
    grabs,
    state::{Comp, tree_root, win_id},
};

/// The output for the popups of a layer surface whose top is `y` below the
/// output's: less what is reserved along the output's top, where the surface
/// lies wholly below that.
fn below_the_bar(output: Rectangle<i32, Logical>, usable: Rectangle<i32, Logical>, y: i32) -> Rectangle<i32, Logical> {
    let reserved = usable.loc.y.saturating_sub(output.loc.y);
    if usable.is_empty() || reserved <= 0 || y < reserved {
        return output;
    }
    let mut room = output;
    room.loc.y += reserved;
    room.size.h -= reserved;
    room
}

/// The most parents a popup has, its window counted: menus are a few deep.
const POPUP_PARENTS_MAX: usize = 32;

/// In a surface's data once it has had a popup (`Comp::popup_refused`).
struct HadPopup;

/// The surface a popup opened from; None: it has none yet (a layer surface's,
/// until it is given), or its popup is gone.
pub(crate) fn popup_parent(surface: &WlSurface) -> Option<WlSurface> {
    with_states(surface, |s| s.data_map.get::<XdgPopupSurfaceData>().and_then(|d| d.lock().unwrap().parent.clone()))
}

/// Whether a popup is in the tree of its window or layer surface. That tree alone is looked into:
/// the popup manager's own search copies every client's.
pub(crate) fn in_its_tree(popup: &WlSurface) -> bool {
    std::iter::successors(Some(popup.clone()), popup_parent)
        .last()
        .is_some_and(|root| PopupManager::popups_for_surface(&root).any(|(p, _)| p.wl_surface() == popup))
}

/// The walk of a popup's parents up to a window or a layer surface, or why
/// they may not be its.
fn popup_parents(surface: &WlSurface) -> Result<(), &'static str> {
    let mut walked = vec![surface.clone()];
    let mut at = surface.clone();
    while let Some(parent) = popup_parent(&at) {
        if walked.contains(&parent) {
            return Err("a popup's parent repeats");
        }
        match get_role(&parent) {
            None => return Err("a popup's parent has no role"),
            Some(XDG_POPUP_ROLE) if walked.len() == POPUP_PARENTS_MAX => return Err("a popup has too many parents"),
            Some(XDG_POPUP_ROLE) => {}
            Some(_) => return Ok(()),
        }
        walked.push(parent.clone());
        at = parent;
    }
    Ok(())
}

/// A grab given to a client (`Comp::client_grab`).
pub struct ClientGrab {
    /// The serial of a drag begun from inside the popup grab's menu, while that drag may
    /// have the pointer (`drag_asked`).
    pub drag: Option<Serial>,
    pub client: ClientId,
    pub serial: Serial,
    /// For a popup grab, its toplevel: the keyboard goes back there when
    /// the grab is ended.
    pub popup_root: Option<WlSurface>,
    /// For a popup grab, the popups of this chain it was given to, the first first: what a
    /// finish of the menu takes, and what is under it (finished.rs).
    pub given: Vec<PopupSurface>,
    /// For a popup grab, the grab itself: what it holds once one of its
    /// popups is gone (`popup_gone`).
    pub popup: Option<smithay::desktop::PopupGrab<Comp>>,
    /// For a popup grab, the window that had the keyboard as it began
    /// (`Comp::keyboard_had`). None: nobody had it (a press on the desktop
    /// came before), and a bar's menu leaves it so (T879).
    pub had: Option<WlSurface>,
}

/// How long after its app closed a bar's menu a popup may follow it (`Comp::follows_menu`).
const MENU_FOLLOWED: Duration = Duration::from_secs(1);

/// What a bar's menu leaves as its app closes it (`Comp::menu_closes`).
pub struct MenuLeft {
    /// The bar's own surface.
    bar: WlSurface,
    /// The serials of its client's input till then.
    serials: Vec<Serial>,
    /// The person's last press then, by its number.
    press: u64,
    at: Instant,
}

impl Comp {
    /// A popup's parents are walked by the compositor, at most
    /// `POPUP_PARENTS_MAX` of them, and none may repeat. A popup gets its
    /// parent in two places, xdg_surface.get_popup and the layer surface's
    /// get_popup, and each asks here first; every other walk, up the parents
    /// or down the popups' tree, relies on it.
    ///
    /// It holds for a popup's whole life because nothing above it is given
    /// another parent: a parent has its role already, and a surface gets a
    /// new popup only once its last is gone, with none open from it.
    ///
    /// One that does not pass ends its client: true, and it is left with no
    /// parent and in no tree. The program that draws the locked screen has
    /// none, whatever it is of (lock_program.rs): true, and that one is told
    /// to go.
    pub(crate) fn popup_refused(&mut self, popup: &PopupSurface, new: bool) -> bool {
        let surface = popup.wl_surface();
        let is_locks = surface.client().is_some_and(|c| crate::shell::draws_lock(&c));
        let why = match popup_parents(surface) {
            Err(why) => why,
            Ok(()) if is_locks => {
                // (One of a layer surface comes here twice.)
                if new {
                    popup.send_popup_done();
                }
                return true;
            }
            Ok(()) if !new || with_states(surface, |s| s.data_map.insert_if_missing_threadsafe(|| HadPopup)) => return false,
            // A surface whose popups come and go (a menu hidden and shown).
            Ok(()) => {
                let mut others = self.xdg_shell_state.popup_surfaces().iter().filter(|p| p.alive() && p.xdg_popup() != popup.xdg_popup());
                if !others.any(|p| p.wl_surface() == surface || popup_parent(p.wl_surface()).as_ref() == Some(surface)) {
                    // The ones gone leave the tree now, not at the next frame.
                    self.popups.cleanup();
                    return false;
                }
                "the surface has a popup, or one is open from it"
            }
        };
        with_states(surface, |s| {
            if let Some(d) = s.data_map.get::<XdgPopupSurfaceData>() {
                d.lock().unwrap().parent = None;
            }
        });
        tracing::warn!("popup: protocol error invalid_popup_parent: {why}");
        popup.xdg_popup().post_error(xdg_wm_base::Error::InvalidPopupParent, why);
        true
    }

    /// Where a popup is kept, in its parent's coordinates: a window's within
    /// the usable area (the output less the reserving pieces, as windows are
    /// placed), so that a menu slides or flips off the bar and the dock rather
    /// than under them, as a menu does on macOS; a layer surface's (the bar's
    /// own menus) within the whole output, less the bar for one that lies below
    /// it (the dock's). The popup's offsets are the client's numbers: the sums
    /// saturate rather than overflow.
    pub(crate) fn unconstrain_popup(&self, popup: &PopupSurface) {
        fn sub(a: Point<i32, Logical>, b: Point<i32, Logical>) -> Point<i32, Logical> {
            (a.x.saturating_sub(b.x), a.y.saturating_sub(b.y)).into()
        }
        fn add(popup: Point<i32, Logical>, root: Point<i32, Logical>) -> Point<i32, Logical> {
            (popup.x.saturating_add(root.x), popup.y.saturating_add(root.y)).into()
        }
        let Ok(root) = find_popup_root_surface(&PopupKind::Xdg(popup.clone())) else { return };
        let screen = self.surface_screen(&root);
        let mut target = self.output_rect(screen);
        if let Some(window) = self.window_for_surface(&root)
            && let Some(geo) = self.space.element_geometry(&window)
        {
            // From the window's place, in its app's points (app_scale.rs).
            target = self.usable_rect(screen);
            target.loc = sub(target.loc, geo.loc);
            target = crate::app_scale::own_area(target, crate::app_scale::of(&root));
            target.loc = sub(target.loc, get_popup_toplevel_coords(&PopupKind::Xdg(popup.clone())));
        } else {
            // Read before the map is held: it takes the map too.
            let usable = self.usable_rect(screen);
            let map = layer_map_for_output(&self.screens[screen].output);
            if let Some(l) = map.layer_for_surface(&root, WindowSurfaceType::TOPLEVEL)
                && let Some(geo) = map.layer_geometry(l)
            {
                // From the layer surface's place, which is from its own screen's corner.
                let corner = target.loc;
                target = below_the_bar(target, usable, geo.loc.y);
                target.loc = sub(sub(target.loc, corner), add(get_popup_toplevel_coords(&PopupKind::Xdg(popup.clone())), geo.loc));
            }
        }
        popup.with_pending_state(|state| {
            state.geometry = state.positioner.get_unconstrained_geometry(target);
        });
    }

    /// A popup grab is allowed when the popup's root is a mapped window (or
    /// layer surface), the serial is that of a key or button press this
    /// client was sent since it last got the keyboard, or of the release of
    /// such a key (`pressed_as`), and the client has the
    /// keyboard or the pointer now; or it follows a menu of the same bar
    /// (`follows_menu`); or the client already holds the popup
    /// grab (a nested menu). Neither the pointer nor the keyboard may be
    /// grabbed by anything else: a client can have the focus of a keyboard
    /// that something else holds, and that gives it no menu (T890). While the
    /// screen is locked or a question for a password stands, each one is
    /// refused, also where the app has the keys beside the question: the
    /// pointer is the question's.
    pub(crate) fn popup_grab_allowed(&self, surface: &PopupSurface, seat: &WlSeat, serial: Serial) -> Result<(), &'static str> {
        let seat = Seat::<Self>::from_resource(seat).ok_or("unknown seat")?;
        let root = find_popup_root_surface(&PopupKind::Xdg(surface.clone())).map_err(|_| "no root")?;
        let mapped = self.windows_in_sight().any(|w| w.toplevel().is_some_and(|t| t.wl_surface() == &root))
            || layer_map_for_output(&self.screens[self.surface_screen(&root)].output).layer_for_surface(&root, WindowSurfaceType::TOPLEVEL).is_some();
        if !mapped {
            return Err("its window is not mapped");
        }
        let client = surface.wl_surface().client().ok_or("no client")?.id();
        if self.out_of_reach(&client) {
            return Err("its client is not answering");
        }
        // Its app may have the input all the same: in the dialog.
        if self.window_for_surface(&root).is_some_and(|w| self.holder(&w).is_some()) {
            return Err("a dialog holds its window");
        }
        let keyboard = seat.get_keyboard().ok_or("no keyboard")?;
        let pointer = seat.get_pointer().ok_or("no pointer")?;
        let holds_grab = keyboard.with_grab(|_, g| g.is::<smithay::desktop::PopupKeyboardGrab<Self>>()).unwrap_or(false)
            && keyboard.current_focus().and_then(|f| f.client()).is_some_and(|c| c.id() == client);
        let pressed = self.pressed_as(serial);
        let from_input = self.recent_input.iter().any(|(s, c)| *s == pressed && *c == client);
        // And the client has the input now, not only a moment ago.
        let has = |f: Option<WlSurface>| f.and_then(|f| f.client()).is_some_and(|c| c.id() == client);
        let has_input = has(keyboard.current_focus()) || has(pointer.current_focus().map(|f| f.0));
        if !(holds_grab || from_input && has_input) {
            self.follows_menu(&root, &client, pressed).unwrap_or(Err(if from_input {
                "the client has neither the keyboard nor the pointer"
            } else {
                "the serial is not of an input event sent to this client"
            }))?;
        }
        if keyboard.is_grabbed() && !(holds_grab || keyboard.has_grab(serial)) {
            return Err("the keyboard is grabbed");
        }
        if pointer.is_grabbed() && !(holds_grab || pointer.has_grab(serial)) {
            return Err("the pointer is grabbed");
        }
        // (Last, so that one after a menu keeps its own reason, `follows_menu`.)
        if self.is_taken_from(&root) {
            return Err("the screen is locked, a question stands or personal setup shows");
        }
        Ok(())
    }

    /// Whether a popup of `root`'s may have its grab for the menu that `root`, a bar, had before it; none
    /// if no such menu left anything (`menu_closes`).
    ///
    /// A bar never takes the keyboard, so with its menu closed its client has nothing left to ask with.
    /// Two things come after a menu all the same: the menu of the next title that the pointer goes to
    /// (T879), and what was chosen may ask something (a network's password, T2389). Both are the
    /// person's doing while the press that was the last one as the menu closed still is, and has given
    /// nothing else, for `MENU_FOLLOWED`. Not under the lock, while an app opens or past a surface that
    /// holds the keyboard. `menu_left_asked` has how often.
    fn follows_menu(&self, root: &WlSurface, client: &ClientId, pressed: Serial) -> Option<Result<(), &'static str>> {
        let left = self.menu_left.as_ref().filter(|m| m.bar == *root)?;
        let presses = &self.activation.presses;
        Some(if self.input_is_taken() {
            Err("after a menu: the screen is locked, or a question stands")
        } else if self.is_opening() {
            Err("after a menu: an app opens")
        } else if self.exclusive_layer().is_some() {
            Err("after a menu: a surface holds the keyboard")
        } else if left.at.elapsed() >= MENU_FOLLOWED {
            Err("after a menu: too late")
        } else if presses.number() != left.press || !presses.is_unused_on(client) {
            Err("after a menu: its press is not the last one, or gave something already")
        } else if !left.serials.contains(&pressed) {
            Err("after a menu: the serial is not of an input event sent to this client")
        } else {
            Ok(())
        })
    }

    /// `popup` asked for its grab, and it was given or not: what a menu of its bar left is gone with
    /// that, and so is the press, so that it gives one popup. But where the pointer is on the bar as it
    /// is given, a menu gives way to the next title's: that is one menu left open by another name, and
    /// as it closes in its turn it leaves the same again. This ends with any press or key that goes
    /// elsewhere, and with the pointer's leaving the bar: the one after that is the last.
    ///
    /// Accepted, as only the shell has bars:
    /// - A subsurface of the bar's counts as the bar, wherever it reaches.
    /// - The next title's menu opened by an arrow key with the pointer off the bar spends that key: the
    ///   pointer opens another title's only after a press or a key more. It looks as a question does.
    /// - A dialog that came while the menu was open does not end this: what follows opens over it, as the
    ///   menu was.
    pub(crate) fn menu_left_asked(&mut self, popup: &PopupSurface, is_given: bool) {
        let Ok(root) = find_popup_root_surface(&PopupKind::Xdg(popup.clone())) else { return };
        let Some(left) = self.menu_left.take_if(|m| m.bar == root) else { return };
        // The bar itself, not another surface of its client's that came to be under the pointer.
        let under = self.seat.get_pointer().unwrap().current_focus().map(|f| f.0);
        let is_next_title = is_given && under.is_some_and(|s| s.alive() && tree_root(&s) == root);
        // (A later press is another's: not this one's to spend.)
        if !is_next_title
            && self.activation.presses.number() == left.press
            && let Some(client) = root.client()
        {
            self.activation.presses.take(&client.id());
        }
    }

    /// Runs `end`, in which a menu of `root`'s that its app closes gives the keyboard back, and keeps
    /// what it leaves if `root` is a bar that never takes the keyboard: only the shell has such
    /// surfaces. `serial`: the one its grab was asked for with. The bar's serials are no longer in
    /// `recent_input` then (`focus_changed`), and stay out of it.
    pub(crate) fn menu_closes(&mut self, root: Option<&WlSurface>, serial: Serial, end: impl FnOnce(&mut Self)) {
        let bar = root.filter(|r| r.alive() && self.layer_of(r).is_some() && !self.layer_takes_keyboard(r));
        let left = bar.and_then(|bar| {
            let client = bar.client()?.id();
            let presses = &self.activation.presses;
            // Many keys in the menu push the press that opened it out of the list.
            let serials = self.recent_input.iter().filter(|(_, c)| *c == client).map(|(s, _)| *s).chain([self.pressed_as(serial)]).collect();
            presses.is_unused_on(&client).then(|| MenuLeft { bar: bar.clone(), serials, press: presses.number(), at: Instant::now() })
        });
        end(self);
        self.menu_left = left;
    }

    /// Whether a popup that has a parent is in no tree: dismissed, or never tracked.
    pub(crate) fn popup_is_gone(&self, popup: &PopupSurface) -> bool {
        popup.get_parent_surface().is_some() && !in_its_tree(popup.wl_surface())
    }

    /// The press a popup grab's `serial` stands for: itself, or for the
    /// release of a key the serial of its press. So a release is good only
    /// while its press is still in `recent_input` for the asking client:
    /// whatever drops the press (the keyboard going elsewhere, the lock, the
    /// way out) drops the release with it, and the release gives a client
    /// nothing that the press does not give at that moment.
    fn pressed_as(&self, serial: Serial) -> Serial {
        self.key_releases.iter().find(|(r, _)| *r == serial).map_or(serial, |(_, p)| *p)
    }

    /// What a popup grab is judged on, for the log (T357): the serial and
    /// whose input it was, where the keyboard and the pointer are, their
    /// grabs, and the popup's window. Written only when the debug lines of
    /// `rouge_compositor::popup_grab` are on (`ROUGE_COMPOSITOR_LOG`).
    pub(crate) fn popup_grab_report(&self, surface: &PopupSurface, serial: Serial) -> String {
        let who = |s: Option<WlSurface>| match s {
            None => "none".to_string(),
            Some(s) => match (s.client(), self.window_for_surface(&s)) {
                (Some(c), Some(w)) => format!("{:?} (window {})", c.id(), win_id(&w)),
                (Some(c), None) => format!("{:?} (not a window)", c.id()),
                (None, _) => "a dead surface".to_string(),
            },
        };
        let keyboard = self.seat.get_keyboard().unwrap();
        let pointer = self.seat.get_pointer().unwrap();
        let client = surface.wl_surface().client().map(|c| c.id());
        let pressed = self.pressed_as(serial);
        let serial_of = self.recent_input.iter().find(|(s, _)| *s == pressed).map(|(_, c)| format!("{c:?}"));
        let root = find_popup_root_surface(&PopupKind::Xdg(surface.clone())).ok();
        let window = root.as_ref().and_then(|r| self.window_for_surface(r));
        format!(
            "serial {:?} (input of {}; {} remembered), client {:?} (answering {}), keyboard {} (grabbed {}), pointer {} (grabbed {}), window {}",
            serial,
            serial_of.as_deref().unwrap_or("no client remembered"),
            self.recent_input.len(),
            client,
            client.as_ref().is_none_or(|c| !self.client_stuck(c)),
            who(keyboard.current_focus()),
            keyboard.is_grabbed(),
            who(pointer.current_focus().map(|f| f.0)),
            pointer.is_grabbed(),
            window.map_or("none (not mapped, or a layer surface's)".to_string(), |w| format!(
                "{} mapped {} mode {:?}",
                win_id(&w),
                self.windows_in_sight().any(|e| e == &w),
                crate::mode::mode_of(&w)
            )),
        )
    }

    /// `wl_data_device.start_drag`, before the library has it: false if it is not to see it.
    ///
    /// The library starts a drag only for the serial of the pointer's (or a finger's) grab,
    /// and while a menu is open that grab is the menu's, begun by an earlier press. So for a
    /// press sent since, still down, on the surface the drag names, a grab of that press is
    /// put in the menu's place, which the drag's then replaces. The menu keeps the
    /// keyboard, and gets the pointer back after the drag (`menu_takes_pointer_back`).
    /// Any other request that no grab answers is told so: its source is cancelled.
    pub(crate) fn drag_asked(&mut self, source: Option<&WlDataSource>, origin: &WlSurface, serial: Serial) -> bool {
        use smithay::desktop::{PopupKeyboardGrab, PopupPointerGrab};
        self.release_comes();
        let pointer = self.seat.get_pointer().unwrap();
        let grab_serial = pointer.with_grab(|s, g| g.is::<PopupPointerGrab<Comp>>().then_some(s)).flatten();
        let menu = self.client_grab.as_ref().filter(|g| grab_serial == Some(g.serial)).and_then(|g| Some((g.serial, g.popup.clone()?)));
        let allowed = match &menu {
            // And the press was sent to the app that asks.
            None => {
                (pointer.has_grab(serial) || self.seat.get_touch().is_some_and(|t| t.has_grab(serial)))
                    && !self.recent_input.iter().any(|(s, c)| *s == serial && origin.client().is_none_or(|o| o.id() != *c))
            }
            Some((menu_serial, _)) => self.last_press.as_ref().is_some_and(|p| {
                p.serial == serial
                    && self.buttons_down.contains(&p.button)
                    && p.surface.alive()
                    && p.surface.client().map(|c| c.id()) == origin.client().map(|c| c.id())
                    // The press that opened the menu: whatever the library took before.
                    && (serial == *menu_serial || tree_root(&p.surface) == tree_root(origin))
            }),
        };
        if !allowed {
            tracing::debug!("drag refused: no press that is still down answers it");
            if let Some(s) = source {
                s.cancelled();
            }
            return false;
        }
        let (Some((menu_serial, grab)), Some(button)) = (menu, self.last_press.as_ref().map(|p| p.button)) else { return true };
        // (The keyboard's grab under a serial no grab has while the pointer's is replaced:
        // else the library takes the keyboard from the menu; `grab` has why.)
        let keyboard = self.seat.get_keyboard().unwrap();
        let holds_keyboard = keyboard.with_grab(|s, g| s == menu_serial && g.is::<PopupKeyboardGrab<Comp>>()).unwrap_or(false);
        if holds_keyboard {
            keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), smithay::utils::SERIAL_COUNTER.next_serial());
        }
        // No surface in its start: the library drops a grab whose surface has gone, and the
        // app may close its menu as the drag begins.
        let start = smithay::input::pointer::GrabStartData { focus: None, button, location: pointer.current_location() };
        pointer.set_grab(self, grabs::SpentGrab(start), serial, Focus::Keep);
        if holds_keyboard {
            keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), menu_serial);
        }
        if let Some(g) = self.client_grab.as_mut() {
            g.drag = Some(serial);
        }
        true
    }

    /// The drag from inside a menu is over, however it ended: the menu, if it is still
    /// there, holds the pointer again, so that a press outside closes it.
    pub fn menu_takes_pointer_back(&mut self) {
        use smithay::desktop::PopupPointerGrab;
        if self.drag.is_some() {
            return;
        }
        let pointer = self.seat.get_pointer().unwrap();
        if pointer.is_grabbed() {
            return;
        }
        let Some(g) = self.client_grab.as_mut().filter(|g| g.drag.is_some()) else { return };
        g.drag = None;
        let Some((serial, grab)) = g.popup.clone().map(|p| (g.serial, p)) else { return };
        self.popups.cleanup();
        if !grab.has_ended() {
            pointer.set_grab(self, PopupPointerGrab::new(&grab), serial, Focus::Keep);
            self.pointer_recheck = true;
        }
    }

    /// The keyboard once a menu's grab has ended. `root`: the window or the
    /// layer surface the menu hangs from; `had`: `ClientGrab::had`.
    /// While an app opens, to nobody, whatever the menu was of (opening.rs).
    /// Else to the root, if it is a window on screen or a layer surface that
    /// takes the keyboard. A bar never takes it: back to the window that had it
    /// (`give_back`), which stayed active while the menu had the keyboard; or to
    /// nobody, if nobody had it as the menu opened and no window is active now,
    /// so that a menu opened and closed activates nothing (T879). With the root
    /// gone, back too, or on to the top (T441).
    pub fn keyboard_after_menu(&mut self, root: Option<WlSurface>, had: Option<WlSurface>) {
        // The menu ends as the screen is locked: who had it is known (lock.rs).
        if self.input_is_taken() && !self.personal_setup_in_front() {
            return;
        }
        let is_exclusive = self.exclusive_layer().is_some();
        if self.is_opening() && !is_exclusive {
            return self.opening_take();
        }
        let keyboard = self.seat.get_keyboard().unwrap();
        match root.filter(|r| r.alive()) {
            // The dock that was brought the keyboard by its key has it again (dock_keys.rs).
            Some(r) if self.window_of(&r).is_some() || self.layer_takes_keyboard(&r) || self.dock_keys_has(&r) && !is_exclusive => {
                if self.dock_keys_has(&r) && had.is_some() {
                    self.focus_return = had;
                }
                // Its window, held by a dialog by now, is not given it.
                if let Some(w) = self.window_of(&r).filter(|w| self.holder(w).is_some()) {
                    self.focus_window(&w);
                } else if keyboard.current_focus().as_ref() != Some(&r) {
                    self.give_keyboard(Some(r), smithay::utils::SERIAL_COUNTER.next_serial());
                }
            }
            Some(r) if had.is_none() && !self.top_is_active() && self.layer_of(&r).is_some() && !is_exclusive => self.keyboard_to_nobody(),
            // To the surface that takes it from the menu, and back after.
            _ if is_exclusive => {
                if had.is_some() {
                    self.focus_return = had;
                }
                self.keyboard_to_top();
            }
            _ => {
                if !self.give_back(had.as_ref()) {
                    self.keyboard_to_top();
                }
            }
        }
    }

    /// `moves` gives the keyboard back to a window, which drops the serials of the clients it left
    /// (`focus_changed`). A press just made on a layer surface, a bar, is kept: its serial, and the
    /// surface it was on. The bar's menu may still be asked for with it, as with a press on a bar while
    /// no app opens, and with none before it. Only the shell has layer surfaces.
    pub(crate) fn bar_keeps_press(&mut self, press: Option<(Serial, WlSurface)>, moves: impl FnOnce(&mut Self)) {
        let kept = press.filter(|(_, on)| on.alive() && self.layer_of(on).is_some()).and_then(|(serial, on)| Some((serial, on.client()?.id())));
        moves(self);
        if let Some(kept) = kept.filter(|k| !self.recent_input.contains(k)) {
            self.recent_input.push_back(kept);
        }
    }

    /// A popup gone while a popup grab holds the input (its client
    /// destroyed it: Escape in a menu): the keyboard goes in this turn to
    /// what the grab holds now, the popup under it, or its window once no
    /// grabbing popup is left; an ended grab lets the pointer go too.
    /// Smithay's grabs look only at their next key or pointer event, so
    /// the window stayed without the keyboard until then (T583). A popup
    /// outside the grab (a tooltip) leaves the grab's topmost popup where
    /// it was: nothing moves.
    pub(crate) fn popup_gone(&mut self) {
        use smithay::desktop::{PopupKeyboardGrab, PopupPointerGrab};
        let Some((serial, grab, had)) = self.client_grab.as_ref().and_then(|g| Some((g.serial, g.popup.clone()?, g.had.clone()))) else { return };
        let keyboard = self.seat.get_keyboard().unwrap();
        let pointer = self.seat.get_pointer().unwrap();
        let holds_keyboard = keyboard.with_grab(|s, g| s == serial && g.is::<PopupKeyboardGrab<Comp>>()).unwrap_or(false);
        let holds_pointer = pointer.with_grab(|s, g| s == serial && g.is::<PopupPointerGrab<Comp>>()).unwrap_or(false);
        if !holds_keyboard && !holds_pointer {
            return;
        }
        // The popup leaves the grab's list here, not at the next frame.
        self.popups.cleanup();
        let ended = grab.has_ended();
        // The topmost grabbing popup alive, else the grab's window.
        let to = grab.current_grab();
        if holds_keyboard {
            if ended {
                keyboard.unset_grab(self);
                self.menu_closes(to.clone().as_ref(), serial, |state| state.keyboard_after_menu(to, had));
            } else if keyboard.current_focus() != to {
                // The grab takes the focus it holds itself.
                self.give_keyboard(to, smithay::utils::SERIAL_COUNTER.next_serial());
            }
        }
        if ended {
            if holds_pointer {
                pointer.unset_grab(self, smithay::utils::SERIAL_COUNTER.next_serial(), smithay::backend::input::InputTime::now());
            }
            // A drag from inside the menu goes on: it is the client's grab now.
            self.client_grab = self.client_grab.take().and_then(|g| {
                let serial = g.drag.filter(|s| pointer.has_grab(*s))?;
                Some(ClientGrab { client: g.client, serial, popup_root: None, popup: None, had: None, drag: None, given: Vec::new() })
            });
        }
    }

    /// A press at `pos` while a popup grab of ours holds the pointer, on
    /// nothing or on a surface of another client than the grab's: the whole
    /// chain dismissed and both grabs ended here; true if so, and the press
    /// is then the caller's to keep from every client (T583).
    pub(crate) fn menu_press_outside(&mut self, pos: Point<f64, Logical>) -> bool {
        use smithay::desktop::PopupPointerGrab;
        let Some((client, serial, grab)) = self.client_grab.as_ref().and_then(|g| Some((g.client.clone(), g.serial, g.popup.clone()?))) else {
            return false;
        };
        let pointer = self.seat.get_pointer().unwrap();
        if !pointer.with_grab(|s, g| s == serial && g.is::<PopupPointerGrab<Comp>>()).unwrap_or(false) {
            return false;
        }
        let under = self.surface_under(pos).map(|(s, _)| s);
        if under.and_then(|s| s.client()).is_some_and(|c| c.id() == client) {
            return false;
        }
        self.end_menus(serial, grab);
        true
    }

    /// The chain of menus a popup grab of ours holds (`client_grab`, its
    /// serial and its grab) dismissed, and what is left of the grab ended.
    /// The keyboard's part first, as in `popup_gone`: the pointer grab's own
    /// end would put the keyboard on the chain's root, also on a bar that
    /// never takes it (T879).
    pub(crate) fn end_menus(&mut self, serial: Serial, grab: smithay::desktop::PopupGrab<Self>) {
        self.end_menus_to(serial, grab, None);
    }

    /// The same, with who gets the keyboard if the menus had it (else
    /// `keyboard_after_menu` says who).
    pub(crate) fn end_menus_to(&mut self, serial: Serial, mut grab: smithay::desktop::PopupGrab<Self>, to: Option<&WlSurface>) {
        use smithay::desktop::PopupUngrabStrategy;
        let (root, had) = self.client_grab.take().map_or((None, None), |g| (g.popup_root, g.had));
        let _ = grab.ungrab(PopupUngrabStrategy::All);
        self.menu_grabs_end(serial, root, had, to);
    }

    /// The keyboard's and the pointer's part of the end of a popup grab of
    /// ours, `serial`'s: whatever of the two it still holds is given back, the
    /// keyboard first (`end_menus`), to `to` or else to who
    /// `keyboard_after_menu` says for the chain's `root` and who `had` it.
    /// Also for a finished chain, which keeps the grab's list (finished.rs).
    pub(crate) fn menu_grabs_end(&mut self, serial: Serial, root: Option<WlSurface>, had: Option<WlSurface>, to: Option<&WlSurface>) {
        use smithay::desktop::{PopupKeyboardGrab, PopupPointerGrab};
        let keyboard = self.seat.get_keyboard().unwrap();
        if keyboard.with_grab(|s, g| s == serial && g.is::<PopupKeyboardGrab<Comp>>()).unwrap_or(false) {
            keyboard.unset_grab(self);
            match to {
                Some(to) => self.give_keyboard(Some(to.clone()), smithay::utils::SERIAL_COUNTER.next_serial()),
                None => self.keyboard_after_menu(root, had),
            }
        }
        let pointer = self.seat.get_pointer().unwrap();
        if pointer.with_grab(|s, g| s == serial && g.is::<PopupPointerGrab<Comp>>()).unwrap_or(false) {
            pointer.unset_grab(self, smithay::utils::SERIAL_COUNTER.next_serial(), smithay::backend::input::InputTime::now());
        }
        // The pointer's focus follows what is under it now, at the loop's pass.
        self.pointer_recheck = true;
    }

    /// The buttons that are down as the menus of a window that a dialog holds
    /// now have closed (dialogs.rs, `hold_begins`): each press ends here, and its
    /// release, when it comes, goes to nobody. The window is told of the end of
    /// one that was made in it, the one that opened the menu; one made in the
    /// menu is ended by the menu's own end, and a release now could choose from
    /// it.
    pub(crate) fn menu_presses_end(&mut self, window: &Window) {
        // Each press ends here for its client, and with it the pointer's being
        // kept for one.
        self.held_press = None;
        let Some(surface) = window.toplevel().map(|t| t.wl_surface().clone()) else { return };
        // Its surface's origin, as `win_hit` has it: its geometry is in its
        // app's points (app_scale.rs).
        let from = window.geometry().loc.to_f64().upscale(crate::app_scale::of_window(window));
        let at = (self.space.element_location(window).unwrap_or_default() + self.mode_offset(window)).to_f64() + self.space.rest_points(window) - from;
        let pointer = self.seat.get_pointer().unwrap();
        let time = smithay::backend::input::InputTime::now();
        let down = self.buttons_down.iter().copied().filter(|b| !self.kept_presses.contains(b));
        let (in_menu, in_window): (Vec<u32>, Vec<u32>) = down.partition(|b| self.menu_presses.contains(b));
        for (buttons, focus) in [(in_menu, None), (in_window, Some((surface.into(), at)))] {
            if buttons.is_empty() {
                continue;
            }
            let (location, serial) = (pointer.current_location(), smithay::utils::SERIAL_COUNTER.next_serial());
            pointer.motion(self, focus, &smithay::input::pointer::MotionEvent { location, serial, time });
            for button in buttons {
                let (state, serial) = (smithay::backend::input::ButtonState::Released, smithay::utils::SERIAL_COUNTER.next_serial());
                pointer.button(self, &smithay::input::pointer::ButtonEvent { button, state, serial, time });
                self.press_kept(button);
            }
            pointer.frame(self);
        }
    }

    /// A layer surface goes, or is taken off the screen: a menu of its still
    /// open goes with it. Nobody would see it, and it would keep the keyboard
    /// (T879).
    pub fn end_menus_of(&mut self, layer: &WlSurface) {
        // A finished one is off `client_grab` (finished.rs).
        self.finished_goes();
        let menu = self.client_grab.as_ref().filter(|g| g.popup_root.as_ref() == Some(layer)).and_then(|g| Some((g.serial, g.popup.clone()?)));
        if let Some((serial, grab)) = menu {
            self.end_menus(serial, grab);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_docks_popups_are_kept_below_the_bar_and_the_bars_own_are_not() {
        let rect = |x, y, w, h| Rectangle::<i32, Logical>::new((x, y).into(), (w, h).into());
        // A second output, its bar 28 high and its dock 88.
        let (output, usable) = (rect(1200, 0, 600, 400), rect(1200, 28, 600, 284));
        assert_eq!(below_the_bar(output, usable, 284), rect(1200, 28, 600, 372));
        assert_eq!(below_the_bar(output, usable, 28), rect(1200, 28, 600, 372));
        assert_eq!(below_the_bar(output, usable, 0), output);
        // No bar, and pieces that reserve all of it.
        assert_eq!(below_the_bar(output, rect(1200, 0, 600, 312), 284), output);
        assert_eq!(below_the_bar(output, rect(1200, 400, 600, 0), 400), output);
    }
}
