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
//!   press: it takes a new one. A **soft end** (only the pointer's place no longer fits: a
//!   confinement's region changed, the window moved from under it) does not.
//! - **A banner** ends nothing: it came by itself. While a window holds the pointer, the pointer
//!   goes through it (`surface_under`). What the person opens takes the keyboard, and ends it.
//! - **A visit to the menu** by its key ([`Comp::hold_lends`]) ends a hold hard too, but the press
//!   counts again if the keyboard comes straight back, with nothing in between.

use smithay::{
    backend::input::InputTime,
    desktop::Window,
    input::pointer::{ClickGrab, CursorImageStatus, PointerHandle, RelativeMotionEvent},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{IsAlive, Logical, Point},
    wayland::{
        compositor::{RegionAttributes, SubsurfaceCachedState, get_parent, with_states},
        pointer_constraints::{ConstraintRemove, PointerConstraint, PointerConstraintsHandler, with_pointer_constraint},
    },
};

use crate::{
    decorations::WinHit,
    state::{Comp, client_id, has_buffer, win_id},
};

/// Halvings that find how far a confined pointer gets: to under a thousandth of a point, for the
/// longest motion there is.
const HALVINGS: u32 = 32;

#[derive(Default)]
pub struct Hold {
    /// The window that has the keyboard, as last looked.
    front: Option<u64>,
    /// The window the person last pressed a button in, with nothing since that led away.
    pressed: Option<u64>,
    /// The window whose press stood as the menu's key gave the bar the keyboard. It counts again
    /// as the keyboard comes back to it; anything else in between drops this.
    lent: Option<u64>,
    held: Option<Held>,
    /// The windows whose cursor is the arrow, whatever they ask: the pointer was taken back from
    /// them. Until a press in that window, or its end.
    arrows: Vec<Arrow>,
    /// Which of them the pointer is over.
    over: Option<u64>,
    /// The screens are being laid out again: what is held stands until that is done.
    is_laying_out: bool,
}

pub struct Held {
    surface: WlSurface,
    window: Window,
    is_locked: bool,
    /// The surface's corner, from the window's place.
    offset: Point<f64, Logical>,
    /// Where a lock's app says it draws its own pointer, in the surface's own points.
    hint: Option<Point<f64, Logical>>,
}

struct Arrow {
    window: u64,
    /// The last cursor its app asked for, for the next press in the window.
    asked: Option<CursorImageStatus>,
}

impl Hold {
    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    pub fn is_locked(&self) -> bool {
        self.held.as_ref().is_some_and(|h| h.is_locked)
    }

    /// A cursor is asked for: false if it is not to be shown yet.
    pub fn cursor_asked(&mut self, image: &CursorImageStatus) -> bool {
        let Some(arrow) = self.over.and_then(|w| self.arrows.iter_mut().find(|a| a.window == w)) else { return true };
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
        if self.hold_is_elsewhere() {
            return None;
        }
        let keyboard = self.seat.get_keyboard()?;
        // (A held button's own grab is every press's; any other is a menu's, a move's or a drag's.)
        let is_taken = self.seat.get_pointer()?.with_grab(|_, g| !g.is::<ClickGrab<Comp>>()).unwrap_or(false);
        if keyboard.is_grabbed() || is_taken {
            return None;
        }
        let window = self.window_of(&keyboard.current_focus()?)?;
        self.hold_fits(&window).then_some(window)
    }

    /// Whether something of the desktop's has the input.
    fn hold_is_elsewhere(&self) -> bool {
        self.input_is_taken()
            || self.paused.question().is_some()
            || self.switching().is_some()
            || self.exclusive_layer().is_some()
            || self.edge_is_wanted()
            || self.dock_move.is_some()
            || self.drag.is_some()
            || self.swipe.is_some()
            || self.held_press.is_some()
    }

    /// Whether the window is seen, its app answers, and no dialog holds it.
    fn hold_fits(&self, window: &Window) -> bool {
        let is_seen = self.windows_in_sight().any(|w| w == window);
        let is_deaf = client_id(window).is_none_or(|id| self.out_of_reach(&id));
        is_seen && !is_deaf && self.holder(window).is_none()
    }

    /// The menu's key is about to give the bar the keyboard. (Pressed again, the bar has it: what
    /// was lent stays.)
    pub fn hold_lends(&mut self) {
        let focus = self.seat.get_keyboard().and_then(|k| k.current_focus());
        if let Some(window) = focus.and_then(|f| self.window_of(&f)) {
            self.hold.lent = self.hold.pressed.filter(|id| *id == win_id(&window));
        }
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

    /// Whether the window itself is what is at `pos` among the windows.
    fn hold_is_over(&self, window: &Window, pos: Point<f64, Logical>) -> bool {
        matches!(self.window_hit(pos), WinHit::Surface(s, _) if self.window_of(&s).as_ref() == Some(window))
    }

    /// Whether another window, or a piece of the desktop's over this one, is at `pos`.
    fn hold_is_covered(&self, window: &Window, pos: Point<f64, Logical>) -> bool {
        match self.window_hit(pos) {
            // (No window: this one moved from there.)
            WinHit::Nothing => return false,
            WinHit::Frame(w, _) if &w != window => return true,
            WinHit::Surface(s, _) if self.window_of(&s).as_ref() != Some(window) => return true,
            _ => {}
        }
        self.surface_under(pos).is_some_and(|(s, _)| self.window_of(&s).as_ref() != Some(window))
    }

    /// The held surface's corner as it stands now; as it was, once the surface is gone.
    fn hold_corner(&self, held: &Held) -> Option<Point<f64, Logical>> {
        let place = self.space.element_location(&held.window)?;
        let kept = place.to_f64() + held.offset;
        if !held.surface.alive() {
            return Some(kept);
        }
        let (mut surface, mut inside) = (held.surface.clone(), Point::<i32, Logical>::default());
        while let Some(parent) = get_parent(&surface) {
            inside += with_states(&surface, |s| s.cached_state.get::<SubsurfaceCachedState>().current().location);
            surface = parent;
        }
        if held.window.toplevel().is_none_or(|t| t.wl_surface() != &surface) {
            return Some(kept);
        }
        // (As the window's surfaces are placed to be hit: decorations.rs, `window_hit`.)
        let k = crate::app_scale::of_window(&held.window);
        let g = held.window.geometry().loc;
        let off = self.mode_offset(&held.window);
        let from: Point<f64, Logical> = (f64::from(place.x) + f64::from(off.x) + f64::from(inside.x - g.x) * k, f64::from(place.y) + f64::from(off.y) + f64::from(inside.y - g.y) * k).into();
        Some(from + self.space.rest_points(&held.window))
    }

    /// The window with the keyboard is `front` now (`focus_changed`, and each look): a press
    /// elsewhere is forgotten, but one that is about to bring its window forward (D213).
    pub fn hold_front_is(&mut self, front: Option<u64>) {
        if front == self.hold.front {
            return;
        }
        self.hold.front = front;
        // Another window in between: what the menu's key lent is gone.
        if front.is_some() && self.hold.lent != front {
            self.hold.lent = None;
        }
        if self.hold.pressed != front && !self.hold_is_coming() {
            self.hold.pressed = None;
        }
    }

    /// The pressed window comes forward with the release of its press.
    fn hold_is_coming(&self) -> bool {
        self.activating.as_ref().is_some_and(|a| Some(a.window_id()) == self.hold.pressed)
    }

    /// The arrow over a window it was taken back from.
    fn hold_cursor(&mut self, pointer: &PointerHandle<Comp>) {
        if self.hold.arrows.is_empty() {
            self.hold.over = None;
            return;
        }
        let open: Vec<u64> = self.windows().chain(self.unmapped.iter()).map(win_id).collect();
        self.hold.arrows.retain(|a| open.contains(&a.window));
        let under = pointer.current_focus().and_then(|f| self.window_of(&f)).map(|w| win_id(&w));
        let over = under.filter(|w| self.hold.arrows.iter().any(|a| a.window == *w));
        if over != self.hold.over {
            self.hold.over = over;
            if over.is_some() {
                self.cursor_status = CursorImageStatus::default_named();
                self.schedule_redraw();
            }
        }
    }

    /// Ends what may no longer hold, then starts what may now.
    pub fn hold_follow(&mut self) {
        if self.hold.is_laying_out {
            return;
        }
        let pointer = self.seat.get_pointer().unwrap();
        let front = self.seat.get_keyboard().and_then(|k| k.current_focus()).and_then(|f| self.window_of(&f)).map(|w| win_id(&w));
        self.hold_front_is(front);
        self.hold_cursor(&pointer);
        if self.hold.held.is_none() && self.hold.pressed.is_none() && self.hold.lent.is_none() {
            return;
        }
        let allowed = self.hold_window();
        if let Some(lent) = self.hold.lent {
            // (A menu's grab may outlast its keyboard by a turn: it is waited out.)
            if allowed.as_ref().map(win_id) == Some(lent) {
                self.hold_counts(lent);
            } else if self.hold_is_elsewhere() || !self.windows().any(|w| win_id(w) == lent && self.hold_fits(w)) {
                self.hold.lent = None;
            }
        }
        // (What ends a hold hard forgets the press also with nothing held.)
        if self.hold.pressed != allowed.as_ref().map(win_id) && self.hold.held.is_none() && !self.hold_is_coming() {
            self.hold.pressed = None;
        }
        let may = allowed.filter(|w| self.hold.pressed == Some(win_id(w)));
        if let Some(held) = &self.hold.held {
            let at = pointer.current_location();
            if may.as_ref() != Some(&held.window) || held.is_locked && self.hold_is_covered(&held.window, at) {
                return self.hold_end(true);
            }
            let (surface, is_locked) = (held.surface.clone(), held.is_locked);
            // (A lock's region says where it may begin; it ends if its window leaves the pointer.)
            let is_under = is_locked && self.hold_is_over(&held.window, at);
            let found = surface.alive().then(|| with_pointer_constraint(&surface, &pointer, |c| c.filter(|c| c.is_active()).map(|c| c.region().cloned()))).flatten();
            // (Not active: the library ends it where the pointer's focus leaves the surface.)
            // (A surface taken off the screen while its window stays ends it too.)
            let is_good = found.is_some_and(|region| if is_locked { is_under && has_buffer(&surface) } else { self.hold_allows(&surface, region.as_ref(), at).is_some() });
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
        let Some((is_locked, region)) = with_pointer_constraint(&surface, &pointer, |c| {
            let c = c.filter(|c| !c.is_active())?;
            Some((matches!(&*c, PointerConstraint::Locked(_)), c.region().cloned()))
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
        // (A hint counts for the lock during which it is given, so none is taken along.)
        self.hold.held = Some(Held { surface, window, is_locked, offset: corner - place.to_f64(), hint: None });
    }

    /// The pointer is free. `is_hard`: it takes a new press to be held again, and the cursor is
    /// the arrow till then. Never from inside the pointer's own calls.
    fn hold_end(&mut self, is_hard: bool) {
        if let Some(held) = self.hold_release(is_hard) {
            let pointer = self.seat.get_pointer().unwrap();
            self.hold_puts_back(&pointer, &held);
        }
    }

    /// The same, the pointer left where it stands.
    fn hold_release(&mut self, is_hard: bool) -> Option<Held> {
        let held = self.hold.held.take()?;
        let pointer = self.seat.get_pointer().unwrap();
        if held.surface.alive() {
            with_pointer_constraint(&held.surface, &pointer, |c| {
                if let Some(c) = c {
                    c.deactivate();
                }
            });
        }
        if is_hard {
            // (A press in another window, since, is that window's.)
            if self.hold.pressed == Some(win_id(&held.window)) {
                self.hold.pressed = None;
            }
            self.hold_shows_arrow(&pointer, &held.window);
        }
        Some(held)
    }

    fn hold_shows_arrow(&mut self, pointer: &PointerHandle<Comp>, window: &Window) {
        let id = win_id(window);
        if !self.hold.arrows.iter().any(|a| a.window == id) {
            self.hold.arrows.push(Arrow { window: id, asked: None });
        }
        if pointer.current_focus().and_then(|f| self.window_of(&f)).is_none_or(|w| win_id(&w) != id) {
            return;
        }
        self.hold.over = Some(id);
        let arrow = CursorImageStatus::default_named();
        if self.cursor_status != arrow {
            let was = std::mem::replace(&mut self.cursor_status, arrow);
            if let Some(a) = self.hold.arrows.iter_mut().find(|a| a.window == id) {
                a.asked = Some(was);
            }
        }
        self.schedule_redraw();
    }

    /// Where a lock's app said it drew its own pointer, held within the window.
    fn hold_hinted_place(&self, held: &Held) -> Option<Point<f64, Logical>> {
        let hint = held.hint.filter(|h| held.is_locked && h.x.is_finite() && h.y.is_finite())?;
        if !held.surface.alive() {
            return None;
        }
        let (place, corner) = (self.space.element_location(&held.window)?, self.hold_corner(held)?);
        let k = crate::app_scale::of(&held.surface);
        let size = crate::shape::geometry(&held.window).size;
        let least = place.to_f64();
        let most = |from: f64, n: i32| from + (f64::from(n) - 1.0 / 256.0).max(0.0);
        let to = corner + Point::from((hint.x * k, hint.y * k));
        let to: Point<f64, Logical> = (to.x.clamp(least.x, most(least.x, size.w)), to.y.clamp(least.y, most(least.y, size.h))).into();
        Some(self.in_screens(to))
    }

    /// The pointer goes where the hint says, and what is under it is told, once.
    fn hold_puts_back(&mut self, pointer: &PointerHandle<Comp>, held: &Held) {
        if let Some(to) = self.hold_hinted_place(held) {
            pointer.set_location(to);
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
        self.hold.lent = None;
        self.hold_end(true);
    }

    /// The screens are about to be laid out again, and the pointer moved with them.
    pub fn hold_waits(&mut self) {
        self.hold.is_laying_out = true;
    }

    /// They are: what was held is let go, and `to` is where the pointer goes now, or the place a
    /// lock's hint names. The caller moves it there, once.
    pub fn hold_gives_way(&mut self, to: Point<f64, Logical>) -> Point<f64, Logical> {
        self.hold.is_laying_out = false;
        let held = self.hold_release(false);
        held.and_then(|h| self.hold_hinted_place(&h)).unwrap_or(to)
    }

    /// A button went down: in this window, or in none.
    pub fn hold_pressed(&mut self, window: Option<Window>) {
        self.hold.pressed = None;
        self.hold.lent = None;
        if let Some(window) = window {
            self.hold_counts(win_id(&window));
        }
    }

    /// The press in window `id` counts: it may be held, and has its own cursor.
    fn hold_counts(&mut self, id: u64) {
        self.hold.pressed = Some(id);
        self.hold.lent = None;
        let Some(i) = self.hold.arrows.iter().position(|a| a.window == id) else { return };
        let asked = self.hold.arrows.remove(i).asked;
        if self.hold.over == Some(id) {
            self.hold.over = None;
            if let Some(asked) = asked.filter(|a| !matches!(a, CursorImageStatus::Surface(s) if !s.alive())) {
                self.cursor_status = asked;
                self.schedule_redraw();
            }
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
        let corner = self.hold_corner(held)?;
        let k = crate::app_scale::of(&surface);
        // (Nor beyond the screens, where a window may reach.)
        let is_in = |p| self.in_screens(p) == p && self.hold_allows(&surface, region.as_ref(), p).is_some();
        // As far as it gets on a straight line: to the first place outside. The region's own
        // edges cut the line in pieces, each all inside or all outside, so no gap is jumped.
        let reach = |from: Point<f64, Logical>, to: Point<f64, Logical>| {
            let at = |t: f64| -> Point<f64, Logical> { (from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t).into() };
            let mut cuts = vec![1.0];
            for (_, r) in region.iter().flat_map(|r| &r.rects) {
                let across = [r.loc.x, r.loc.x + r.size.w].map(|e| (corner.x + f64::from(e) * k - from.x) / (to.x - from.x));
                let down = [r.loc.y, r.loc.y + r.size.h].map(|e| (corner.y + f64::from(e) * k - from.y) / (to.y - from.y));
                cuts.extend(across.into_iter().chain(down).filter(|t| *t > 0.0 && *t < 1.0));
            }
            cuts.sort_by(f64::total_cmp);
            cuts.dedup();
            let (mut near, mut last) = (from, 0.0);
            let mut far = None;
            for t in cuts {
                let middle = at((last + t) / 2.0);
                if !is_in(middle) {
                    far = Some(middle);
                    break;
                }
                (near, last) = (middle, t);
            }
            let Some(mut far) = far.or_else(|| (!is_in(to)).then_some(to)) else { return to };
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
        let from = self.typing.pointer_goes_to().unwrap_or_else(|| pointer.current_location());
        let straight = reach(from, pos);
        if straight == pos {
            return Some(pos);
        }
        // From there along the edge: across first, then down.
        let across = reach(straight, (pos.x, straight.y).into());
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
        let Some(window) = pointer.current_focus().filter(|f| !self.in_popup(f)).and_then(|f| self.window_of(&f)) else { return };
        if self.hold.pressed != Some(win_id(&window)) || self.hold_window().as_ref() != Some(&window) {
            return;
        }
        // (The library keeps the focus named here for the end of a held button's grab.)
        let focus = match &self.hold.held {
            Some(held) => self.hold_corner(held).map(|corner| (held.surface.clone(), corner)),
            // (What is under it now may be another's, before the pointer's focus has followed.)
            None => {
                let under = self.surface_under(pointer.current_location());
                if !pointer.is_grabbed() && !under.as_ref().is_some_and(|(s, _)| !self.in_popup(s) && self.window_of(s).as_ref() == Some(&window)) {
                    return;
                }
                under
            }
        };
        pointer.relative_motion(self, focus.map(|(s, p)| (s.into(), p)), &RelativeMotionEvent { delta, delta_unaccel, time });
        // (A frame of its own: the pointer's motion may wait, or not be sent at all.)
        pointer.frame(self);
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
