//! The pointer and its buttons: what is under it, its motion, a press and its release, and
//! the compositor's own move and resize of a window.

use smithay::{
    desktop::{LayerSurface, PopupKind, Window, WindowSurfaceType, find_popup_root_surface, layer_map_for_output},
    input::pointer::Focus,
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel,
    reexports::wayland_server::Resource,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{IsAlive, Logical, Point, Rectangle, Serial},
    wayland::shell::wlr_layer::Layer,
    wayland::shell::xdg::PopupSurface,
};

use crate::{
    grabs,
    activation::Stroke,
    grabs::{MoveGrab, ResizeGrab},
    menus::ClientGrab,
    state::{Comp, client_id, has_buffer, tree_root, win_id},
};

/// Within this many points of a window's edge, a modifier drag resizes
/// from that edge (from the corner where two meet).
pub const EDGE_BAND: f64 = 8.0;

/// The keys held with a press that make the compositor move or resize the
/// window, whatever its app does: Control and Command (Ctrl and Logo in
/// xkb's terms), as macOS's own. A default awaiting the owner: the one
/// place to change.
pub fn window_modifiers(m: &smithay::input::keyboard::ModifiersState) -> bool {
    m.ctrl && m.logo
}

/// A press that a popup grab came over (`Comp::held_press`): the client, the
/// buttons it has had down since before the grab, and the surface of its that
/// they were pressed on, with that surface's place.
pub struct HeldPress {
    pub client: smithay::reexports::wayland_server::backend::ClientId,
    pub buttons: Vec<u32>,
    pub on: (WlSurface, Point<f64, Logical>),
    /// The press was on a shell piece's own surface, not on a popup: while
    /// the left button of it is down, that surface hears the pointer also
    /// over the piece's popups, and the release.
    pub is_pieces: bool,
}

impl HeldPress {
    /// Whether the pointer over `under` is told to the surface pressed on.
    fn keeps(&self, under: Option<&WlSurface>) -> bool {
        const BTN_LEFT: u32 = 0x110;
        (self.is_pieces && self.buttons.contains(&BTN_LEFT)) || !under.is_some_and(|s| s.client().is_some_and(|c| c.id() == self.client))
    }
}

/// A first click whose window waits for its release (`Comp::activating`).
pub struct Activating {
    window: Window,
    button: u32,
    pub(crate) serial: Serial,
    /// The popups it has asked for since the press, shown or not (`popup_answers`).
    popups: Vec<WlSurface>,
}

impl Activating {
    pub(crate) fn window_id(&self) -> u64 {
        win_id(&self.window)
    }
}

pub struct LastPress {
    pub(crate) serial: Serial,
    pub(crate) button: u32,
    pub(crate) surface: WlSurface,
}

impl Comp {
    /// The surface under a point, front to back: overlay and top layers,
    /// windows, bottom and background layers. While the screen is locked, what
    /// the program that draws it has there, or none: the cover is over them all.
    /// The pointer is over it then, and has its press there (`button_input`);
    /// what a press does to windows, menus, the launcher and the edge is not
    /// reached (`button_does`), nor is a scroll or a gesture (scroll.rs).
    pub fn surface_under(&self, pos: Point<f64, Logical>) -> Option<(WlSurface, Point<f64, Logical>)> {
        if self.personal_setup_in_front() {
            return self.personal_setup_under(pos);
        }
        if self.input_is_taken() {
            return self.lock_program_under(pos);
        }
        let screen = self.screen_at(pos);
        // (A layer map's places are from its own screen's corner.)
        let corner = self.output_rect(screen).loc;
        // The layer map is locked for each look only: what is under a
        // window asks for it too (the usable area), and it is not reentrant.
        // (Not the map's own `layer_under`: that stops at the first surface that is there, also one that
        // lets the pointer through, and those below it in the layer would have no press.)
        // The bar as it hangs over a full screen window (full_screen_bar.rs).
        let bar = self.bar_reach(screen);
        let layer_hit_among = |layer: Layer, is_asked: &dyn Fn(&LayerSurface) -> bool| {
            let map = layer_map_for_output(&self.screens[screen].output);
            let on_screen = pos - corner.to_f64();
            // (Personal setup that fades out takes nothing: the desktop under it has the input at once.)
            map.layers_on(layer).rev().filter(|l| is_asked(l) && !crate::personal_setup::is_of_setup(l.wl_surface())).find_map(|l| {
                let mut geo = map.layer_geometry(l)?;
                geo.loc.y += self.hiding.of(l.wl_surface())?.round() as i32;
                if let Some((_, up)) = bar.filter(|_| crate::corners::reserves_top(&l.cached_state())) {
                    geo.loc.y -= up.round() as i32;
                }
                l.surface_under(on_screen - geo.loc.to_f64(), WindowSurfaceType::ALL)
                    .map(|(s, p)| (s, (p + geo.loc + corner).to_f64()))
            })
        };
        // What lies beside the desktop's area has its own place, below. A banner came by itself:
        // while a window holds the pointer, the pointer goes through it (pointer_hold.rs).
        let is_held = self.hold.is_held();
        let layer_hit = |layer: Layer| layer_hit_among(layer, &|l| !self.edge.is_it(l.wl_surface()) && !(is_held && self.is_banners_layer(l)));
        // The overlay layer is above everything; the top layer is above
        // windows unless the front window is fullscreen (mode.rs).
        // (Nothing but the question about the paused apps, while it is there: paused.rs.)
        if let Some(question) = self.paused.question() {
            return layer_hit_among(Layer::Overlay, &|l| l.wl_surface() == question);
        }
        if let Some(hit) = layer_hit(Layer::Overlay) {
            return Some(hit);
        }
        let front_full = self.mode_front_fullscreen(screen);
        if let Some((strip, _)) = bar {
            if let Some(hit) = layer_hit_among(Layer::Top, &|l| crate::corners::reserves_top(&l.cached_state())) {
                return Some(hit);
            }
            // Its strip is nobody else's.
            if pos.y < f64::from(corner.y) + strip {
                return None;
            }
        }
        // Beside the desktop's area nothing of it is reached (edge.rs); the bar's
        // menus are over both.
        if !front_full && let Some(strip) = self.edge_strip().filter(|_| screen == self.main_screen()) {
            if let Some(hit) = layer_hit_among(Layer::Top, &|l| crate::corners::reserves_top(&l.cached_state())) {
                return Some(hit);
            }
            if let Some(beside) = self.edge_under(strip, pos) {
                return beside;
            }
        }
        let is_moving = self.screens[screen].row.is_moving();
        if (!front_full || is_moving) && let Some(hit) = layer_hit(Layer::Top) {
            return Some(hit);
        }
        // Nothing of a desktop that moves is where it is seen (row.rs).
        if is_moving {
            return None;
        }
        // A server frame is no client's: nothing under it gets the pointer.
        match self.window_hit(pos) {
            crate::decorations::WinHit::Surface(s, p) => return Some((s, p)),
            crate::decorations::WinHit::Frame(..) => return None,
            crate::decorations::WinHit::Nothing => {}
        }
        if front_full && let Some(hit) = layer_hit(Layer::Top) {
            return Some(hit);
        }
        layer_hit(Layer::Bottom).or_else(|| layer_hit(Layer::Background))
    }

    /// A move or resize grab given to the client of `surface`.
    pub(crate) fn note_client_grab(&mut self, surface: &WlSurface, serial: Serial) {
        // A move or a resize has the pointer now: it finds what is under it.
        self.held_press = None;
        if let Some(c) = surface.client() {
            self.client_grab = Some(ClientGrab { client: c.id(), serial, popup_root: None, popup: None, had: None, drag: None, given: Vec::new() });
        }
    }

    /// A press with `window_modifiers` held on a window: the compositor
    /// moves it (or resizes it from the edge or corner within `EDGE_BAND`),
    /// and the press and its release go to no client.
    fn window_drag(&mut self, w: &Window, button: u32, time: smithay::backend::input::InputTime) {
        let pos = self.seat.get_pointer().unwrap().current_location();
        let Some(loc) = self.space.element_location(w) else { return };
        let rect = Rectangle::new(loc, crate::shape::geometry(w).size);
        let (x0, y0) = (rect.loc.x as f64, rect.loc.y as f64);
        let (x1, y1) = (x0 + rect.size.w as f64, y0 + rect.size.h as f64);
        let mut edges = 0u32;
        if pos.x < x0 + EDGE_BAND {
            edges |= 4; // left
        } else if pos.x >= x1 - EDGE_BAND {
            edges |= 8; // right
        }
        if pos.y < y0 + EDGE_BAND {
            edges |= 1; // top
        } else if pos.y >= y1 - EDGE_BAND {
            edges |= 2; // bottom
        }
        self.window_grab(w, button, time, edges);
    }

    /// The compositor moves a window (`edges` 0) or resizes it from its
    /// edges, from a press of `button` that goes to no client.
    pub fn window_grab(&mut self, w: &Window, button: u32, time: smithay::backend::input::InputTime, edges: u32) {
        use smithay::input::pointer::GrabStartData;
        self.stuck_pressed = None;
        let pointer = self.seat.get_pointer().unwrap();
        let pos = pointer.current_location();
        let Some(loc) = self.space.element_location(w) else { return };
        let rect = Rectangle::new(loc, crate::shape::geometry(w).size);
        let start_data = GrabStartData { focus: None, button, location: pos };
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        // A window maximized or fullscreen is moved, not resized (the
        // modifier press took it out before this; a bar drag takes a
        // maximized one out at its first motion: grabs.rs, mode.rs).
        let edges = if crate::mode::mode_of(w) == crate::mode::Mode::Normal { edges } else { 0 };
        match xdg_toplevel::ResizeEdge::try_from(edges) {
            Ok(e) if edges != 0 => {
                let grab = ResizeGrab::start(start_data, w.clone(), e, rect, Some((time.micros() / 1000) as u32));
                // Smithay's leave at Focus::Clear cancels a hold too; this does not depend on it (T449).
                self.cancel_hold();
                pointer.set_grab(self, grab, serial, Focus::Clear);
            }
            _ => {
                // Smithay's leave at Focus::Clear cancels a hold too; this does not depend on it (T449).
                self.cancel_hold();
                pointer.set_grab(self, MoveGrab::new(start_data, w.clone(), loc, Some((time.micros() / 1000) as u32)), serial, Focus::Clear);
            }
        }
        self.grab_window = Some(w.clone());
        // The press goes to the grab, which hands it to no surface.
        let state = smithay::backend::input::ButtonState::Pressed;
        pointer.button(self, &smithay::input::pointer::ButtonEvent { button, state, serial, time });
        pointer.frame(self);
    }

    /// A button from the seat. The launcher's key waits for the last to be up
    /// (launcher.rs), and for all that its release does.
    pub fn button_input(&mut self, button: u32, state: smithay::backend::input::ButtonState, time: smithay::backend::input::InputTime) {
        if self.typing.waits(crate::typing::Waiting::Button(button, state, time)) {
            return;
        }
        self.release_comes();
        let is_down = state == smithay::backend::input::ButtonState::Pressed;
        if !is_down {
            self.activation.presses.went_up(button, std::time::Instant::now());
        }
        // A press on a dark screen only lights it (unused.rs).
        let only_lights = is_down && self.unused.only_lights;
        if is_down && !self.keys_are_taken() && self.asking_was_missed() {
            self.button_is_down(button);
            return self.press_kept(button);
        }
        if only_lights && !self.lock.is_shut() {
            self.button_is_down(button);
            return self.press_kept(button);
        }
        if self.personal_setup_in_front() {
            return self.personal_setup_button(button, state, time);
        }
        // Locked: known to be held, and nobody's but the locked screen's
        // (lock_program.rs). The release of one pressed before is nobody's either
        // (lock.rs), and one pressed now is let go after the lock without a word
        // to anybody. The same while a question for an administrator stands.
        if self.input_is_taken() {
            let is_shut = self.lock.is_shut();
            let is_its = self.buttons_down.contains(&button) && !self.kept_presses.contains(&button);
            self.buttons_down.retain(|b| *b != button);
            self.kept_presses.retain(|b| *b != button);
            if is_down {
                self.button_is_down(button);
                if is_shut && !only_lights {
                    self.between_wakes();
                }
                if only_lights || !self.lock_program_press(button, time) {
                    self.press_kept(button);
                    if is_shut && !only_lights {
                        self.between_press();
                    }
                }
            } else if is_its {
                self.lock_program_release(button, time);
            }
            return;
        }
        if is_down && self.opening_doubles(button) {
            self.button_is_down(button);
            return self.press_kept(button);
        }
        // It reaches an app or the desktop: a pause in the keys is over (administrator.rs).
        if is_down {
            self.asking_pointed();
        }
        // Up, or down again: it no longer keeps the pointer for a menu. Taken
        // out here, whatever way `button_does` returns.
        let was_held = self.held_press_lets_go(button);
        let before = self.last_press.as_ref().map(|p| p.serial);
        self.button_does(button, state, time);
        if was_held {
            self.refresh_pointer_focus();
        }
        if is_down {
            self.opening_clicked(button);
        }
        // After it, by what the person saw under the pointer.
        // (`last_press` is still an older one if this one went to nobody.)
        let press = self.last_press.as_ref().filter(|p| is_down && Some(p.serial) != before).map(|p| (p.serial, tree_root(&p.surface)));
        if is_down {
            // The window it was delivered to, and not to a menu of it: it may hold the pointer now.
            let pressed = press.as_ref().zip(self.last_press.as_ref()).filter(|(_, p)| !self.in_popup(&p.surface));
            self.hold_pressed(pressed.and_then(|(_, p)| self.window_of(&p.surface)));
        }
        self.opening_button(is_down, self.activating.as_ref().is_some_and(|a| a.button == button), press);
        if state == smithay::backend::input::ButtonState::Released && self.buttons_down.is_empty() {
            self.launcher_released();
        }
    }

    /// The held press, while a button of it is down.
    fn held_down(&self) -> Option<&HeldPress> {
        self.held_press.as_ref().filter(|h| h.buttons.iter().any(|b| self.buttons_down.contains(b)))
    }

    /// `button` taken out of the held press; true if it was one of it.
    fn held_press_lets_go(&mut self, button: u32) -> bool {
        let Some(h) = self.held_press.as_mut() else { return false };
        let Some(i) = h.buttons.iter().position(|b| *b == button) else { return false };
        h.buttons.remove(i);
        if h.buttons.is_empty() {
            self.held_press = None;
        }
        true
    }

    fn button_is_down(&mut self, button: u32) {
        if !self.buttons_down.contains(&button) && self.buttons_down.len() < 32 {
            self.buttons_down.push(button);
        }
    }

    /// A press focuses the window of the surface hit (a click on a layer
    /// surface above a window leaves the window).
    fn button_does(&mut self, button: u32, state: smithay::backend::input::ButtonState, time: smithay::backend::input::InputTime) {
        let pointer = self.seat.get_pointer().unwrap();
        let pos = pointer.current_location();
        // Another button held when this one is pressed (none of the shape's
        // own handling starts then).
        let others_held = self.buttons_down.iter().any(|b| *b != button);
        let mut is_on_words = false;
        if state == smithay::backend::input::ButtonState::Pressed {
            self.glide_end();
            // (A press on the words to choose from goes on with the word, and with what it is typed in.)
            is_on_words = self.word_list_press(pos);
            if !is_on_words {
                self.typing_breaks_off();
            }
            // (Before anything is looked for under it.)
            self.rows_rest();
            self.button_is_down(button);
            // A new press decides its own release (`press_kept`).
            self.kept_presses.retain(|b| *b != button);
            self.menu_presses.retain(|b| *b != button);
            // The person's last press from here on, sent to no client until
            // it is (below): wherever this function returns before that, no
            // client has it and the tokens made before it are over.
            self.activation.presses.pressed(std::time::Instant::now(), crate::launched::step_now(), Stroke::Command);
            self.question_press_look();
            self.launcher_forget();
            let under = self.surface_under(pos).map(|(s, _)| s);
            self.dock_keys_press(under.as_ref());
            // (Before a menu of the bar's is ended by it.)
            self.bar_pressed(pos);
        } else {
            self.drag_released_at = Some(pos);
            self.buttons_down.retain(|b| *b != button);
            self.pointer_recheck |= self.hiding.hides();
        }
        if state == smithay::backend::input::ButtonState::Released && self.frame_release(button, pos) {
            return;
        }
        // A release whose press went to no client goes to none either
        // (Astra 14).
        if state == smithay::backend::input::ButtonState::Released
            && let Some(i) = self.kept_presses.iter().position(|b| *b == button)
        {
            self.kept_presses.remove(i);
            return;
        }
        // A window that is moved from the dock is put down by a press, which does nothing else
        // (dock_move.rs).
        if state == smithay::backend::input::ButtonState::Pressed && self.dock_move.is_some() {
            self.dock_move_ends();
            self.press_kept(button);
            return;
        }
        // While an app is chosen a press ends the choice, and goes on as any press (one held
        // from before goes on too, with what it drags); but for one on the row of apps, which is
        // its own, and one beside it, which does nothing else (switcher_row.rs).
        if state == smithay::backend::input::ButtonState::Pressed && self.switching().is_some() && self.switcher_row_press(pos) {
            self.press_kept(button);
            return;
        }
        // A press outside the open launcher closes it and does nothing else
        // (launcher.rs).
        if state == smithay::backend::input::ButtonState::Pressed && !is_on_words && self.launcher_press_outside(pos) {
            self.press_kept(button);
            return;
        }
        // With the desktop's edge in, a press on the desktop gives it back and
        // does nothing else, and one beside it that is on nothing does nothing
        // (edge.rs).
        if state == smithay::backend::input::ButtonState::Pressed && !is_on_words && self.edge_press(pos) {
            self.press_kept(button);
            return;
        }
        // The modifier press is the person's way out (mode.rs, `take_out`),
        // first, whatever grab a client holds and whatever is under the
        // pointer; then it moves the window under the pointer (a popup's:
        // its toplevel's), or resizes it from its edges if it was `Normal`.
        // A maximized one comes out under the pointer and is moved. The
        // press goes to no client.
        if state == smithay::backend::input::ButtonState::Pressed
            && self.seat.get_keyboard().is_some_and(|k| window_modifiers(&k.modifier_state()))
        {
            let under = self.window_at(pos);
            let was_normal = under.as_ref().is_some_and(|w| crate::mode::mode_of(w) == crate::mode::Mode::Normal);
            self.take_out();
            if let Some(w) = under
                && self.space.element_location(&w).is_some()
            {
                if crate::mode::mode_of(&w) != crate::mode::Mode::Normal {
                    self.mode_take_out(&w, pos);
                }
                self.press_on(&w);
                if was_normal {
                    self.window_drag(&w, button, time);
                } else {
                    self.window_grab(&w, button, time, 0);
                }
            }
            self.press_kept(button);
            return;
        }
        // A press outside a menu chain, on nothing or on another client's
        // surface, dismisses the chain and is consumed (D63): no client gets
        // it or its release, and the keyboard goes back to the menus' window,
        // which stays the active one. Smithay's popup pointer grab would hand
        // the same press to the surface under the pointer once it has
        // dismissed the chain (T583; docs/upstream.md).
        if state == smithay::backend::input::ButtonState::Pressed && self.menu_press_outside(pos) {
            self.press_kept(button);
            return;
        }
        // A second button, with one still down in a window that a dialog holds
        // since, or whose app is paused since: only what was begun before is that window's to end.
        if state == smithay::backend::input::ButtonState::Pressed
            && pointer.is_grabbed()
            && let Some(w) = pointer.current_focus().and_then(|f| self.window_of(&f)).filter(|w| self.holder(w).is_some() || client_id(w).is_some_and(|id| self.client_paused(&id)))
        {
            self.press_on(&w);
            self.press_kept(button);
            return;
        }
        let mut first_click = None;
        // With a press still held for a menu that has gone, a second button's
        // press goes to that press's surface, as with any held button: so it
        // focuses and activates nothing under the pointer.
        if state == smithay::backend::input::ButtonState::Pressed && !pointer.is_grabbed() && self.held_down().is_none() {
            if self.surface_under(pos).is_none()
                && let crate::decorations::WinHit::Frame(w, part) = self.window_hit(pos)
                // With another button held, only a server frame's own parts
                // take a press; a stuck window's content takes none, framed
                // by the server or not (S8).
                && (!others_held || (part != crate::decorations::Part::Stuck && w.toplevel().is_some_and(crate::decorations::decorated)))
            {
                self.frame_press(&w, part, button, time);
                self.press_kept(button);
                return;
            }
            if let Some((s, _)) = self.surface_under(pos) {
                if let Some(w) = self.window_of(&s) {
                    self.ping_window(&w);
                    // The window's drag region (shape.rs): the compositor
                    // moves it, as a press on a bar does; the client sees none.
                    // The primary button alone, with no other held, and
                    // never under a popup (the surface hit is the toplevel's).
                    // It raises and activates at the press, as a bar does.
                    if button == 0x110
                        && !others_held
                        && !self.in_popup(&s)
                        && self.in_drag_region(&w, pos - self.space.rest_points(&w))
                    {
                        self.focus_window(&w);
                        self.frame_press(&w, crate::decorations::Part::Bar, button, time);
                        self.press_kept(button);
                        return;
                    }
                    // The first click (D213): a press on an inactive window
                    // goes to its app first, so that the app reads its
                    // window as inactive at the press; the window comes
                    // forward afterwards (`activating`). While a layer
                    // holds the keyboard, as before.
                    if self.window_active(&w) || self.exclusive_layer().is_some() {
                        self.focus_window(&w);
                    } else {
                        first_click = Some(w);
                    }
                } else if let Some(root) = self.layer_root(&s) {
                    if self.layer_takes_keyboard(&root) {
                        if self.exclusive_layer().is_none_or(|e| e == root) {
                            self.focus_layer(&root);
                        }
                    } else if self.layer_of(&root) == Some(Layer::Background) {
                        // The background piece is the desktop; a bar or a
                        // strip that never takes the keyboard leaves the
                        // focus where it is, as the Mac's menu bar does.
                        self.desktop_press();
                    }
                }
            } else if matches!(self.window_hit(pos), crate::decorations::WinHit::Nothing) {
                // Nothing under the press: the desktop.
                self.desktop_press();
            }
        }
        let pressed = state == smithay::backend::input::ButtonState::Pressed;
        if !pressed
            && let Some(w) = self.activating.as_ref().filter(|a| a.button == button).map(|a| a.window.clone())
            && self.is_told_of_copy_first(&w)
        {
            self.activating = None;
            return self.release_waits(w, button, time);
        }
        let grabbed = pointer.is_grabbed();
        // A press with no grab goes to what is under the pointer now, not to
        // a focus the scene left stale.
        if pressed && !grabbed {
            self.pointer_recheck = true;
            self.pointer_follow();
        }
        // What the compositor itself finds under the press: the one surface
        // on which a press may count as the person's press in a window
        // (mode.rs), and only if the press is delivered to it.
        let hit = if pressed && !grabbed { self.surface_under(pos).map(|(s, _)| s) } else { None };
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        let target = pointer.current_focus().map(|f| f.0);
        if pressed {
            self.note_input(serial, target.as_ref());
            if let Some(c) = target.as_ref().and_then(|t| t.client()) {
                self.copy_again(&c.id());
            }
            if target.as_ref().is_some_and(|s| self.in_popup(s)) && self.menu_presses.len() < 32 {
                self.menu_presses.push(button);
            }
        }
        pointer.button(self, &smithay::input::pointer::ButtonEvent { button, state, serial, time });
        pointer.frame(self);
        if pressed {
            self.last_press = target.clone().map(|surface| LastPress { serial, button, surface });
        } else {
            self.menu_takes_pointer_back();
        }
        // Whom a press went to is read after it, as every grab sends it to
        // the focus it has or leaves: none during a move, a resize or a drag,
        // another client's when it ended a menu's grab. A release went to the
        // focus before it, which it may have ended.
        if pressed {
            if let Some(t) = pointer.current_focus()
                && let Some(c) = t.client()
            {
                self.activation.presses.sent(c.id(), serial.into());
                self.activation.presses.went_down(c.id(), button, std::time::Instant::now());
                self.question_pressed(&t.0);
                self.memory_pressed(&t.0);
            }
        } else if let Some(c) = target.as_ref().and_then(|t| t.client()) {
            self.activation.presses.followed(&c.id(), serial.into());
        }
        if let Some(s) = hit.as_ref()
            && target.as_ref() == Some(s)
        {
            self.mode_press_delivered(s, pos);
        }
        if let Some(w) = first_click {
            // Delivered to the window's own surface: it waits for the
            // release. Gone elsewhere (the focus moved under the press):
            // forward now, as before.
            if target.as_ref().and_then(|t| self.window_of(t)).as_ref() == Some(&w) {
                self.activating = Some(Activating { window: w, button, serial, popups: Vec::new() });
            } else {
                self.focus_window(&w);
            }
        } else if !pressed && self.activating.as_ref().is_some_and(|a| a.button == button) {
            let a = self.activating.take().unwrap();
            if self.space.element_location(&a.window).is_some() {
                self.focus_window(&a.window);
            }
        }
    }

    /// A press on the desktop (T560): the windows lose the keyboard and are
    /// shown inactive, as a click on the desktop makes the active window
    /// inactive on the Mac; nothing is raised and their order is kept. Then
    /// nothing has the keyboard until a window is pressed (the first click,
    /// D213) or maps. Not while a layer surface holds the keyboard
    /// exclusively; a layer surface that has it without holding it loses it
    /// too, and no window gets it back when that layer goes.
    fn desktop_press(&mut self) {
        if self.exclusive_layer().is_some() {
            return;
        }
        self.opening_ends();
        self.windows_inactive();
    }

    /// The app answered its window's first click (serial `serial`) with a
    /// popup grab, a move or a resize: the window comes forward now.
    pub(crate) fn activate_for(&mut self, serial: Serial) {
        if self.activating.as_ref().is_some_and(|a| a.serial == serial) {
            self.activate_waiting();
        }
    }

    /// The window that waits for its first click's release comes forward.
    fn activate_waiting(&mut self) {
        if let Some(a) = self.activating.take()
            && self.space.element_location(&a.window).is_some()
        {
            self.focus_window(&a.window);
        }
    }

    /// A popup asked for while a first click is held, by the window pressed on: a menu
    /// without a grab (a browser's) is known by this alone. Its submenu has the same window.
    pub(crate) fn popup_asked(&mut self, popup: &PopupSurface) {
        let Some(a) = self.activating.as_mut() else { return };
        let Ok(root) = find_popup_root_surface(&PopupKind::Xdg(popup.clone())) else { return };
        if a.window.toplevel().is_some_and(|t| t.wl_surface() == &root) && a.popups.len() < 8 {
            a.popups.push(popup.wl_surface().clone());
        }
    }

    /// Such a popup's first picture, the button still down, is the app's answer to the press.
    pub(crate) fn popup_answers(&mut self, surface: &WlSurface) {
        if self.activating.as_ref().is_some_and(|a| a.popups.contains(surface)) && has_buffer(surface) {
            self.activate_waiting();
        }
    }

    /// A press went to no client: unless a grab of ours started with it (its
    /// release ends that grab) or a frame button holds it (`frame_release`),
    /// its release is kept from clients too.
    pub(crate) fn press_kept(&mut self, button: u32) {
        let pointer = self.seat.get_pointer().unwrap();
        let grab_of_it = pointer.is_grabbed() && pointer.grab_start_data().is_some_and(|d| d.button == button);
        let framed = self.bar_held.is_some_and(|h| h.button == button);
        if !grab_of_it && !framed && !self.kept_presses.contains(&button) && self.kept_presses.len() < 32 {
            self.kept_presses.push(button);
        }
    }

    /// A move or resize of `w` is over now: its mode changes, it unmaps or
    /// it goes (ruling 3). The grab, if one of ours holds it, ends (a
    /// resize's own end writes its last size only on a mapped window in
    /// `Normal`), and no later commit is placed by the resize. Never from
    /// inside a grab: the pointer's grab is locked there.
    pub fn end_move_resize(&mut self, w: &Window) {
        if self.grab_window.as_ref() == Some(w) {
            let pointer = self.seat.get_pointer().unwrap();
            pointer.unset_grab(self, smithay::utils::SERIAL_COUNTER.next_serial(), smithay::backend::input::InputTime::now());
            self.grab_window = None;
        }
        if let Some(tl) = w.toplevel() {
            grabs::resize_forget(tl.wl_surface());
        }
    }

    /// The window the person sees at `pos`: one of its surfaces or popups,
    /// its frame, or its backdrop (a layer surface above it hides it).
    pub fn window_at(&self, pos: Point<f64, Logical>) -> Option<Window> {
        match self.surface_under(pos) {
            Some((s, _)) => self.window_of(&s),
            None => match self.window_hit(pos) {
                crate::decorations::WinHit::Frame(w, _) => Some(w),
                _ => None,
            },
        }
    }

    /// The pointer's focus again after what is under a still pointer
    /// changed (`pointer_recheck`, `pointer_moved`): from the loop's pass
    /// and before a press, never while a grab holds the pointer (the flags
    /// wait for it to end), never from inside a grab.
    pub fn pointer_follow(&mut self) {
        // (A locked pointer keeps its focus, and what changed under it waits.)
        if self.hold.is_locked() || !self.pointer_recheck && !self.pointer_moved {
            return;
        }
        self.hiding_rule();
        let pointer = self.seat.get_pointer().unwrap();
        if pointer.is_grabbed() {
            return;
        }
        let moved = std::mem::take(&mut self.pointer_moved);
        self.pointer_recheck = false;
        if moved || self.surface_under(pointer.current_location()).map(|(s, _)| s) != pointer.current_focus().map(|f| f.0) {
            self.refresh_pointer_focus();
        }
    }

    /// The pointer moved to `pos`.
    pub fn pointer_to(&mut self, pos: Point<f64, Logical>, time: smithay::backend::input::InputTime) {
        // (A locked pointer stays, a confined one stops at its region: pointer_hold.rs.)
        let Some(pos) = self.hold_constrains(pos) else { return };
        if self.typing.waits(crate::typing::Waiting::Pointer(pos, time)) {
            return;
        }
        let under = self.surface_under(pos);
        self.glide_over(under.as_ref().map(|u| &u.0));
        let pointer = self.seat.get_pointer().unwrap();
        let was = self.screen_at(pointer.current_location());
        self.pointer_motion(&pointer, pos, under, time);
        self.hiding_pointer(pos);
        self.bar_pointer(pos);
        // The pointer is drawn by us: it moved, so the screen it left and the one it is on
        // changed. It is not drawn over the cover (render.rs), but over what a program draws there, or
        // where the cover has a sign to press.
        if !self.lock.is_shut() || self.lock_program.is_seen() || self.between_has_pointer() {
            self.schedule_redraw_on(was.bit() | self.screen_at(pos).bit());
        }
    }

    /// The pointer's focus again, where it stands: after the scene under it
    /// changed (a window mapped, unmapped or gone), without a motion.
    pub fn refresh_pointer_focus(&mut self) {
        let pointer = self.seat.get_pointer().unwrap();
        let pos = pointer.current_location();
        let under = self.surface_under(pos);
        self.glide_over(under.as_ref().map(|u| &u.0));
        self.pointer_motion(&pointer, pos, under, smithay::backend::input::InputTime::now());
    }

    /// The pointer is over nothing, where it stands.
    pub(crate) fn pointer_to_nobody(&mut self) {
        let pointer = self.seat.get_pointer().unwrap();
        self.glide_over(None);
        self.pointer_motion(&pointer, pointer.current_location(), None, smithay::backend::input::InputTime::now());
    }

    /// The pointer's motion to `pos`, where `under` is, for every focus the
    /// compositor itself finds. While a button that was down as a popup grab
    /// began is still down (`held_press`), and nothing of its client is under
    /// the pointer, the events go to the surface it was pressed on, as the
    /// protocol's implicit grab has it, which the popup grab replaced. So the
    /// client hears the release wherever it is: a menu pressed open, dragged
    /// away from and let go. For a shell piece they go there also over the
    /// piece's own popups, with the left button (`HeldPress::is_pieces`): a
    /// menu of the bar is a surface of its own, and the press on its title
    /// chooses the row it is let go on (T3019).
    pub(crate) fn pointer_motion(&mut self, pointer: &smithay::input::pointer::PointerHandle<Self>, pos: Point<f64, Logical>, under: Option<(WlSurface, Point<f64, Logical>)>, time: smithay::backend::input::InputTime) {
        // While the pointer is locked no motion is sent. If that ends here, the end has told the
        // pointer's place already, so a motion to where it stood would take it back.
        if self.hold.is_locked() {
            let was = pointer.current_location();
            self.hold_follow();
            // (Nor one to nobody at the old place, if the end has moved the pointer.)
            if self.hold.is_locked() || pos == was && (under.is_some() || pointer.current_location() != was) {
                return;
            }
        }
        if self.motion_waits(pos, under.as_ref().map(|u| &u.0), time) {
            return;
        }
        let kept = self.held_down().filter(|h| h.on.0.alive() && h.keeps(under.as_ref().map(|(s, _)| s)));
        let under = kept.map(|h| h.on.clone()).or(under).map(|(s, p)| (s.into(), p));
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        pointer.motion(self, under, &smithay::input::pointer::MotionEvent { location: pos, serial, time });
        pointer.frame(self);
    }
}
