//! A window holds the pointer (T1672, D487): `zwp_pointer_constraints_v1`, a lock or a
//! confinement, and `zwp_relative_pointer_v1`, the mouse's own movement.
//!
//! The protocol objects are Smithay's. Whether one is active is decided here alone, and an app
//! has no say in when it ends. The rules, and what an app could try against the person, are in
//! docs/pointer-lock.md.
//!
//! - **Who may**: the window that has the keyboard, once the person has pressed a button in it
//!   since, with the pointer over the surface that asks, and nothing of the desktop's holding the
//!   input ([`Comp::hold_window`]).
//! - **Looked at again** after every turn of the loop and before every motion of a device
//!   ([`Comp::hold_follow`]), so a request waits and becomes active without being asked again.
//! - **A hard end** (the window lost the front, or the person used a way out) also forgets the
//!   press: it takes a new one. A **soft end** (only the pointer's place no longer fits: the
//!   region changed, the window moved) does not.

use smithay::{
    backend::input::InputTime,
    desktop::Window,
    input::pointer::{ClickGrab, CursorIcon, CursorImageStatus, PointerHandle, RelativeMotionEvent},
    reexports::wayland_server::{Resource, backend::ClientId, protocol::wl_surface::WlSurface},
    utils::{IsAlive, Logical, Point},
    wayland::{
        compositor::RegionAttributes,
        pointer_constraints::{ConstraintRemove, PointerConstraint, PointerConstraintsHandler, with_pointer_constraint},
    },
};

use crate::{
    decorations::WinHit,
    state::{Comp, client_id, win_id},
};

/// Halvings that find how far a confined pointer gets: to under a millionth of a point.
const HALVINGS: u32 = 32;

#[derive(Default)]
pub struct Hold {
    /// The window that has the keyboard, as last looked.
    front: Option<u64>,
    /// The window the person last pressed a button in, with nothing since that led away.
    pressed: Option<u64>,
    held: Option<Held>,
    /// Whose cursor is the arrow, whatever it asks: the pointer was taken back from it.
    arrow: Option<Arrow>,
}

struct Held {
    surface: WlSurface,
    window: Window,
    is_locked: bool,
    /// The surface's corner, from the window's place.
    offset: Point<f64, Logical>,
    /// Where a lock's app says it draws its own pointer, in the surface's own points.
    hint: Option<Point<f64, Logical>>,
}

struct Arrow {
    client: ClientId,
    /// The cursor the client wants, for the next press in its window.
    asked: Option<CursorImageStatus>,
}

impl Hold {
    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    pub fn is_locked(&self) -> bool {
        self.held.as_ref().is_some_and(|h| h.is_locked)
    }

    /// The client asks for a cursor: false if it is not to be shown yet.
    pub fn cursor_asked(&mut self, image: &CursorImageStatus) -> bool {
        let Some(arrow) = self.arrow.as_mut() else { return true };
        if matches!(image, CursorImageStatus::Named(CursorIcon::Default)) {
            return true;
        }
        arrow.asked = Some(image.clone());
        false
    }

    /// The lock's app committed a new hint.
    fn hinted(&mut self, surface: &WlSurface, at: Point<f64, Logical>) {
        if let Some(held) = self.held.as_mut().filter(|h| &h.surface == surface) {
            held.hint = Some(at);
        }
    }
}

impl Comp {
    /// The window that may hold the pointer now, but for the press in it: it has the keyboard, is
    /// seen, and nothing else has the input.
    fn hold_window(&self) -> Option<Window> {
        if self.input_is_taken()
            || self.paused.question().is_some()
            || self.switching().is_some()
            || self.exclusive_layer().is_some()
            || self.edge_is_wanted()
            || self.dock_move.is_some()
            || self.drag.is_some()
            || self.swipe.is_some()
            || self.held_press.is_some()
        {
            return None;
        }
        let keyboard = self.seat.get_keyboard()?;
        // (A held button's own grab is every press's; any other is a menu's, a move's or a drag's.)
        let is_taken = self.seat.get_pointer()?.with_grab(|_, g| !g.is::<ClickGrab<Comp>>()).unwrap_or(false);
        if keyboard.is_grabbed() || is_taken {
            return None;
        }
        let window = self.window_of(&keyboard.current_focus()?)?;
        let is_seen = self.windows_in_sight().any(|w| w == &window);
        let is_deaf = client_id(&window).is_none_or(|id| self.out_of_reach(&id));
        (is_seen && !is_deaf && self.holder(&window).is_none()).then_some(window)
    }

    /// The surface's corner, if the pointer at `pos` would be over it and in the region.
    fn hold_allows(&self, surface: &WlSurface, region: Option<&RegionAttributes>, pos: Point<f64, Logical>) -> Option<Point<f64, Logical>> {
        let (under, corner) = self.surface_under(pos)?;
        if &under != surface {
            return None;
        }
        let k = crate::app_scale::of(surface);
        let at: Point<i32, Logical> = (((pos.x - corner.x) / k).floor() as i32, ((pos.y - corner.y) / k).floor() as i32).into();
        region.is_none_or(|r| r.contains(at)).then_some(corner)
    }

    /// Whether the window is what is at `pos` among the windows: none has come over it.
    fn hold_is_over(&self, window: &Window, pos: Point<f64, Logical>) -> bool {
        matches!(self.window_hit(pos), WinHit::Surface(s, _) if self.window_of(&s).as_ref() == Some(window))
    }

    /// Ends what may no longer hold, then starts what may now.
    pub fn hold_follow(&mut self) {
        let pointer = self.seat.get_pointer().unwrap();
        let front = self.seat.get_keyboard().and_then(|k| k.current_focus()).and_then(|f| self.window_of(&f)).map(|w| win_id(&w));
        if front != self.hold.front {
            self.hold.front = front;
            // (A press that brings its window to the front, D213, is kept.)
            if self.hold.pressed != front {
                self.hold.pressed = None;
            }
        }
        if let Some(of) = self.hold.arrow.as_ref().map(|a| a.client.clone())
            && pointer.current_focus().and_then(|f| f.client()).is_none_or(|c| c.id() != of)
        {
            self.hold.arrow = None;
        }
        if self.hold.held.is_none() && self.hold.pressed.is_none() {
            return;
        }
        let may = self.hold_window().filter(|w| self.hold.pressed == Some(win_id(w)));
        if let Some(held) = &self.hold.held {
            let at = pointer.current_location();
            if may.as_ref() != Some(&held.window) || held.is_locked && !self.hold_is_over(&held.window, at) {
                return self.hold_end(true);
            }
            let (surface, is_locked) = (held.surface.clone(), held.is_locked);
            let found = surface.alive().then(|| with_pointer_constraint(&surface, &pointer, |c| c.filter(|c| c.is_active()).map(|c| c.region().cloned()))).flatten();
            // (Not active: the library ends it where the pointer's focus leaves the surface.)
            let is_good = found.is_some_and(|region| is_locked || self.hold_allows(&surface, region.as_ref(), at).is_some());
            if !is_good {
                self.hold_end(false);
            }
            return;
        }
        let Some(window) = may else { return };
        let Some(surface) = pointer.current_focus().map(|f| f.0).filter(|s| s.alive()) else { return };
        if self.window_of(&surface).as_ref() != Some(&window) || self.in_popup(&surface) {
            return;
        }
        let Some((is_locked, hint, region)) = with_pointer_constraint(&surface, &pointer, |c| {
            let c = c.filter(|c| !c.is_active())?;
            let hint = match &*c {
                PointerConstraint::Locked(l) => Some(l.cursor_position_hint()),
                PointerConstraint::Confined(_) => None,
            };
            Some((hint.is_some(), hint.flatten(), c.region().cloned()))
        }) else {
            return;
        };
        let at = pointer.current_location();
        let Some(corner) = self.hold_allows(&surface, region.as_ref(), at) else { return };
        let Some(place) = self.space.element_location(&window) else { return };
        with_pointer_constraint(&surface, &pointer, |c| {
            if let Some(c) = c {
                c.activate();
            }
        });
        self.hold.held = Some(Held { surface, window, is_locked, offset: corner - place.to_f64(), hint });
    }

    /// The pointer is free. `is_hard`: it takes a new press to be held again, and the cursor is
    /// the arrow till then. Never from inside the pointer's own calls.
    fn hold_end(&mut self, is_hard: bool) {
        let Some(held) = self.hold.held.take() else { return };
        let pointer = self.seat.get_pointer().unwrap();
        if held.surface.alive() {
            with_pointer_constraint(&held.surface, &pointer, |c| {
                if let Some(c) = c {
                    c.deactivate();
                }
            });
        }
        if is_hard {
            self.hold.pressed = None;
            self.hold_shows_arrow(&pointer, &held.window);
        }
        self.hold_puts_back(&pointer, &held);
    }

    fn hold_shows_arrow(&mut self, pointer: &PointerHandle<Comp>, window: &Window) {
        let Some(client) = client_id(window) else { return };
        if pointer.current_focus().and_then(|f| f.client()).is_none_or(|c| c.id() != client) {
            return;
        }
        let arrow = CursorImageStatus::default_named();
        let asked = (self.cursor_status != arrow).then(|| std::mem::replace(&mut self.cursor_status, arrow));
        self.hold.arrow = Some(Arrow { client, asked });
        self.schedule_redraw();
    }

    /// The pointer goes where a lock's app said it drew its own, held within the window, and what
    /// is under it is told.
    fn hold_puts_back(&mut self, pointer: &PointerHandle<Comp>, held: &Held) {
        if let Some(hint) = held.hint.filter(|h| held.is_locked && h.x.is_finite() && h.y.is_finite())
            && held.surface.alive()
            && let Some(place) = self.space.element_location(&held.window)
        {
            let k = crate::app_scale::of(&held.surface);
            let size = crate::shape::geometry(&held.window).size;
            let least = place.to_f64();
            let most = |from: f64, n: i32| from + (f64::from(n) - 1.0 / 256.0).max(0.0);
            let to = least + held.offset + Point::from((hint.x * k, hint.y * k));
            let to: Point<f64, Logical> = (to.x.clamp(least.x, most(least.x, size.w)), to.y.clamp(least.y, most(least.y, size.h))).into();
            pointer.set_location(self.in_screens(to));
        }
        if pointer.is_grabbed() {
            self.pointer_recheck = true;
        } else {
            self.refresh_pointer_focus();
        }
        self.schedule_redraw();
    }

    /// The person used a way out: a key or a gesture of the desktop's, or the take-out.
    pub fn hold_leaves(&mut self) {
        self.hold.pressed = None;
        self.hold_end(true);
    }

    /// The compositor is about to move the pointer itself.
    pub fn hold_gives_way(&mut self) {
        self.hold_end(false);
    }

    /// A button went down: in this window, or in none.
    pub fn hold_pressed(&mut self, window: Option<Window>) {
        self.hold.pressed = window.as_ref().map(win_id);
        let Some(client) = window.as_ref().and_then(client_id) else { return };
        if self.hold.arrow.as_ref().is_some_and(|a| a.client == client)
            && let Some(asked) = self.hold.arrow.take().and_then(|a| a.asked)
            && !matches!(&asked, CursorImageStatus::Surface(s) if !s.alive())
        {
            self.cursor_status = asked;
            self.schedule_redraw();
        }
    }

    /// Where a device's motion to `pos` takes the pointer: nowhere while it is locked, and no
    /// further than the region while it is confined.
    pub fn hold_constrains(&mut self, pos: Point<f64, Logical>) -> Option<Point<f64, Logical>> {
        if self.hold.held.is_none() {
            return Some(pos);
        }
        self.hold_follow();
        let Some(held) = &self.hold.held else { return Some(self.in_screens(pos)) };
        if held.is_locked {
            return None;
        }
        let pointer = self.seat.get_pointer().unwrap();
        let surface = held.surface.clone();
        let region = with_pointer_constraint(&surface, &pointer, |c| c.and_then(|c| c.region().cloned()));
        let is_in = |p| self.hold_allows(&surface, region.as_ref(), p).is_some();
        // As far as it gets, and then along the edge: across first, then down.
        let reach = |from: Point<f64, Logical>, to: Point<f64, Logical>| {
            if is_in(to) {
                return to;
            }
            let (mut near, mut far) = (from, to);
            for _ in 0..HALVINGS {
                let middle: Point<f64, Logical> = ((near.x + far.x) / 2.0, (near.y + far.y) / 2.0).into();
                if is_in(middle) {
                    near = middle;
                } else {
                    far = middle;
                }
            }
            near
        };
        let from = pointer.current_location();
        if is_in(pos) {
            return Some(pos);
        }
        let across = reach(from, (pos.x, from.y).into());
        Some(reach(across, (across.x, pos.y).into()))
    }

    /// A device's motion by an amount: the mouse's own movement to the app that may have it, then
    /// the pointer. `raw`: without the pointer's acceleration.
    pub fn pointer_moves(&mut self, by: Point<f64, Logical>, raw: Point<f64, Logical>, time: InputTime) {
        self.hold_relative(by, raw, time);
        let from = self.typing.pointer_goes_to().unwrap_or_else(|| self.seat.get_pointer().unwrap().current_location());
        // (A confined pointer slides along its own edge: it is not held to the screens first.)
        let pos = if self.hold.is_held() { from + by } else { self.in_screens(from + by) };
        self.pointer_to(pos, time);
    }

    /// Only to the window that may hold the pointer, with the pointer's focus in it.
    fn hold_relative(&mut self, delta: Point<f64, Logical>, delta_unaccel: Point<f64, Logical>, time: InputTime) {
        self.hold_follow();
        let pointer = self.seat.get_pointer().unwrap();
        let Some(window) = pointer.current_focus().and_then(|f| self.window_of(&f)) else { return };
        if self.hold.pressed != Some(win_id(&window)) || self.hold_window().as_ref() != Some(&window) {
            return;
        }
        // (The library keeps the focus named here for the end of a held button's grab.)
        let focus = match &self.hold.held {
            Some(held) => self.space.element_location(&held.window).map(|p| (held.surface.clone(), p.to_f64() + held.offset)),
            None => self.surface_under(pointer.current_location()),
        };
        pointer.relative_motion(self, focus.map(|(s, p)| (s.into(), p)), &RelativeMotionEvent { delta, delta_unaccel, time });
        if self.hold.is_locked() {
            pointer.frame(self);
        }
    }
}

impl PointerConstraintsHandler for Comp {
    fn new_constraint(&mut self, _surface: &WlSurface, _pointer: &PointerHandle<Self>) {
        // (The loop's pass looks: `hold_follow`.)
    }

    /// The app let go itself: the press in its window still counts. (A constraint that the
    /// library ends with the pointer's focus is found by `hold_follow`: the pointer is locked
    /// here then, and nothing of it may be asked.)
    fn remove_constraint(&mut self, surface: &WlSurface, pointer: &PointerHandle<Self>, how: ConstraintRemove) {
        if matches!(how, ConstraintRemove::Destroyed(_))
            && let Some(held) = self.hold.held.take_if(|h| &h.surface == surface)
        {
            self.hold_puts_back(pointer, &held);
        }
    }

    fn cursor_position_hint(&mut self, surface: &WlSurface, _pointer: &PointerHandle<Self>, location: Point<f64, Logical>) {
        self.hold.hinted(surface, location);
    }
}
