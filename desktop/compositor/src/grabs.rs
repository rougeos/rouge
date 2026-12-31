//! A window moved or resized by the client's own request (xdg_toplevel's
//! move and resize, made from a button press on its own title bar or edge).
//!
//! After Smithay's `smallvil` example (`grabs/`, MIT, Copyright (c) 2017
//! Victor Berger and Smithay contributors), reduced.

use std::cell::RefCell;

use smithay::{
    backend::input::{InputTime, KeyState, Keycode},
    desktop::Window,
    input::{
        Seat,
        keyboard::{self, KeyboardGrab, KeyboardInnerHandle, ModifiersState},
        pointer::{
            AxisFrame, ButtonEvent, GestureHoldBeginEvent, GestureHoldEndEvent, GesturePinchBeginEvent,
            GesturePinchEndEvent, GesturePinchUpdateEvent, GestureSwipeBeginEvent, GestureSwipeEndEvent,
            GestureSwipeUpdateEvent, GrabStartData, MotionEvent, PointerGrab, PointerInnerHandle, RelativeMotionEvent,
        },
    },
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel,
        wayland_server::{Resource, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Point, Rectangle, Serial, Size},
    wayland::{
        compositor::with_states,
        shell::xdg::SurfaceCachedState,
    },
};

use smithay::utils::IsAlive;

use crate::state::Comp;

/// The grab a move or resize request may take: the pointer's own, started by
/// a press on one of the same client's surfaces.
pub fn check_grab(seat: &Seat<Comp>, surface: &WlSurface, serial: Serial) -> Option<GrabStartData<Comp>> {
    let pointer = seat.get_pointer()?;
    if !pointer.has_grab(serial) {
        return None;
    }
    let start = pointer.grab_start_data()?;
    let (focus, _) = start.focus.as_ref()?;
    focus.id().same_client_as(&surface.id()).then_some(start)
}

/// The pointer's other events pass through unchanged during a grab.
macro_rules! pass_through {
    () => {
        fn relative_motion(
            &mut self,
            data: &mut Comp,
            handle: &mut PointerInnerHandle<'_, Comp>,
            focus: Option<(crate::app_scale::Under, Point<f64, Logical>)>,
            event: &RelativeMotionEvent,
        ) {
            handle.relative_motion(data, focus, event);
        }
        fn axis(&mut self, data: &mut Comp, handle: &mut PointerInnerHandle<'_, Comp>, details: AxisFrame) {
            handle.axis(data, details)
        }
        fn frame(&mut self, data: &mut Comp, handle: &mut PointerInnerHandle<'_, Comp>) {
            handle.frame(data);
        }
        fn gesture_swipe_begin(&mut self, d: &mut Comp, h: &mut PointerInnerHandle<'_, Comp>, e: &GestureSwipeBeginEvent) {
            h.gesture_swipe_begin(d, e)
        }
        fn gesture_swipe_update(&mut self, d: &mut Comp, h: &mut PointerInnerHandle<'_, Comp>, e: &GestureSwipeUpdateEvent) {
            h.gesture_swipe_update(d, e)
        }
        fn gesture_swipe_end(&mut self, d: &mut Comp, h: &mut PointerInnerHandle<'_, Comp>, e: &GestureSwipeEndEvent) {
            h.gesture_swipe_end(d, e)
        }
        fn gesture_pinch_begin(&mut self, d: &mut Comp, h: &mut PointerInnerHandle<'_, Comp>, e: &GesturePinchBeginEvent) {
            h.gesture_pinch_begin(d, e)
        }
        fn gesture_pinch_update(&mut self, d: &mut Comp, h: &mut PointerInnerHandle<'_, Comp>, e: &GesturePinchUpdateEvent) {
            h.gesture_pinch_update(d, e)
        }
        fn gesture_pinch_end(&mut self, d: &mut Comp, h: &mut PointerInnerHandle<'_, Comp>, e: &GesturePinchEndEvent) {
            h.gesture_pinch_end(d, e)
        }
        fn gesture_hold_begin(&mut self, d: &mut Comp, h: &mut PointerInnerHandle<'_, Comp>, e: &GestureHoldBeginEvent) {
            h.gesture_hold_begin(d, e)
        }
        fn gesture_hold_end(&mut self, d: &mut Comp, h: &mut PointerInnerHandle<'_, Comp>, e: &GestureHoldEndEvent) {
            h.gesture_hold_end(d, e)
        }
    };
}

pub struct QuestionGrab {
    pub start_data: GrabStartData<Comp>,
    /// Which question's card: another, or none that may be shown, is not moved.
    pub number: String,
    /// How far it had been moved already.
    pub from: Point<i32, Logical>,
}

impl PointerGrab<Comp> for QuestionGrab {
    fn motion(
        &mut self,
        data: &mut Comp,
        handle: &mut PointerInnerHandle<'_, Comp>,
        _focus: Option<(crate::app_scale::Under, Point<f64, Logical>)>,
        event: &MotionEvent,
    ) {
        handle.motion(data, None, event);
        data.grab_cursor = Some("default");
        if !data.question_moves(&self.number) {
            handle.unset_grab(self, data, event.serial, event.time, true);
            return;
        }
        data.question_place(self.from + (event.location - self.start_data.location).to_i32_round());
    }

    fn button(&mut self, data: &mut Comp, handle: &mut PointerInnerHandle<'_, Comp>, event: &ButtonEvent) {
        handle.button(data, event);
        if !handle.current_pressed().contains(&self.start_data.button) {
            handle.unset_grab(self, data, event.serial, event.time, true);
        }
    }

    pass_through!();

    fn start_data(&self) -> &GrabStartData<Comp> {
        &self.start_data
    }

    fn unset(&mut self, data: &mut Comp) {
        data.grab_cursor = None;
        data.pointer_recheck = true;
    }
}

pub struct MoveGrab {
    pub start_data: GrabStartData<Comp>,
    pub window: Window,
    pub initial: Point<i32, Logical>,
    /// Started on a window that is not `Normal` (a bar drag of a maximized
    /// window, ours or its app's own): taken out at
    /// the first motion of more than a few points (so that a double press
    /// on a bar is not a drag), flagging nothing (mode.rs). The person's way
    /// out is taken at the press instead (`take_out`) and starts this grab
    /// on a window already `Normal`.
    pub take_out_first: bool,
    pub before_first: bool,
    /// Where it resists lining up (align.rs), and the press point less the
    /// frame's origin, taken at the first motion that moves it.
    align: crate::align::Hold,
    offset: Option<Point<f64, Logical>>,
}

impl MoveGrab {
    /// `pressed`: the press's time (milliseconds, the event's own) when the
    /// compositor saw it, the pointer's first sample for its speed.
    pub fn new(start_data: GrabStartData<Comp>, window: Window, initial: Point<i32, Logical>, pressed: Option<u32>) -> Self {
        let take_out_first = crate::mode::mode_of(&window) != crate::mode::Mode::Normal;
        let align = pressed.map_or_else(Default::default, |t| crate::align::Hold::pressed(start_data.location, t));
        MoveGrab { start_data, window, initial, take_out_first, before_first: true, align, offset: None }
    }
}

impl Comp {
    /// What a dragged window lines up with (align.rs): every other mapped
    /// window's frame, bottom to top (a maximized or fullscreen one only
    /// covers), and the output with its usable area. Not the dialogs that move
    /// along with it.
    fn align_scene(&self, except: &Window) -> crate::align::Scene {
        let along = crate::dialogs::along(except);
        // (While a row of desktops moves, none of them is where it is seen.)
        let is_moving = self.screens.ids().any(|s| self.screens[s].row.is_moving());
        let mut others: Vec<_> = self
            .windows_in_sight()
            .filter(|w| !is_moving && *w != except && !along.contains(w))
            .map(|w| (self.whole_of(w), crate::mode::mode_of(w) == crate::mode::Mode::Normal))
            .collect();
        let mut outputs = Vec::new();
        for s in self.screens.ids() {
            let (output, mut usable) = (self.output_rect(s), self.usable_rect(s));
            // The dock's strip ends past what is seen of it, a point or more:
            // windows line up with its own edge, as with a window over them.
            if let Some((drawn, edge, amount)) = self.dock_drawn(s) {
                usable = crate::align::without_strip(output, usable, edge, amount);
                others.push((drawn, true));
            }
            outputs.push((output, usable));
        }
        crate::align::Scene { others, outputs }
    }

    /// The person moves a window to `to`, and its dialogs with it.
    pub fn window_moves(&mut self, w: &Window, to: Point<i32, Logical>) {
        let was = self.space.element_location(w).unwrap_or(to);
        // The screens it leaves and those it comes to, with its dialogs.
        let left = self.screens_of_group(w);
        self.space.relocate_element(w, to);
        crate::state::touch(w);
        self.dialogs_along(w, Point::from((to.x.saturating_sub(was.x), to.y.saturating_sub(was.y))));
        self.schedule_redraw_on(left | self.screens_of_group(w));
    }

    /// Whether the key in Option's place (Alt) is held: a drag then lines up
    /// with nothing.
    fn align_pass_key(&self) -> bool {
        self.seat.get_keyboard().is_some_and(|k| k.modifier_state().alt)
    }

    /// The window's frame as it is (its bar and content, or the content of
    /// a window that draws its own), and its content's place less the
    /// frame's.
    fn align_frame(&self, w: &Window, loc: Point<i32, Logical>) -> (Rectangle<i32, Logical>, Point<i32, Logical>) {
        let frame = self.whole_of(w);
        (frame, loc - frame.loc)
    }
}

impl PointerGrab<Comp> for MoveGrab {
    fn motion(
        &mut self,
        data: &mut Comp,
        handle: &mut PointerInnerHandle<'_, Comp>,
        _focus: Option<(crate::app_scale::Under, Point<f64, Logical>)>,
        event: &MotionEvent,
    ) {
        handle.motion(data, None, event);
        // A move shows the arrow (D63).
        data.grab_cursor = Some("default");
        // A window destroyed or unmapped during the move is not put back.
        if !self.window.alive() || data.space.element_location(&self.window).is_none() {
            handle.unset_grab(self, data, event.serial, event.time, true);
            return;
        }
        // An arrow key has it (dock_move.rs): there exactly, and the pointer's
        // travel counts from here on.
        if let Some(to) = data.dock_move.as_mut().and_then(|m| m.step_to.take()) {
            self.start_data.location = event.location;
            (self.initial, self.before_first) = (to, false);
            (self.align, self.offset) = Default::default();
            data.window_moves(&self.window, to);
            return;
        }
        let delta = event.location - self.start_data.location;
        if self.before_first {
            if delta.x.abs() + delta.y.abs() < crate::decorations::DOUBLE_PRESS_MOVE {
                return;
            }
            self.before_first = false;
            // A press that became a move is no first press of a double
            // press: a press on the bar soon after it is a first press
            // again, not a zoom (T560: the zoom moved the window from under
            // the next press, which then fell on the desktop).
            data.bar_last = None;
            if self.take_out_first {
                self.initial = data.mode_take_out(&self.window, self.start_data.location);
            }
        }
        // A move exists only while the window is `Normal`: a mode it
        // entered during the move ends it, and nothing is moved.
        if crate::mode::mode_of(&self.window) != crate::mode::Mode::Normal {
            handle.unset_grab(self, data, event.serial, event.time, true);
            return;
        }
        // Where the pointer's travel puts it, through the rule of lining up
        // (align.rs), then kept reachable.
        let want = self.initial.to_f64() + delta;
        let loc = match data.space.element_location(&self.window) {
            Some(at) => {
                let (now, bar) = data.align_frame(&self.window, at);
                let press = self.start_data.location;
                let initial = self.initial;
                let offset = *self.offset.get_or_insert_with(|| press - (initial - bar).to_f64());
                let scene = data.align_scene(&self.window);
                let at = crate::align::aligned(
                    want - bar.to_f64(),
                    now,
                    &scene,
                    &data.align,
                    &mut self.align,
                    event.location,
                    (event.time.micros() / 1000) as u32,
                    offset,
                    data.align_pass_key(),
                );
                at + bar
            }
            None => want.to_i32_round(),
        };
        let loc = data.mode_reach(&self.window, loc);
        data.window_moves(&self.window, loc);
        data.dwells(event.location);
    }

    fn button(&mut self, data: &mut Comp, handle: &mut PointerInnerHandle<'_, Comp>, event: &ButtonEvent) {
        handle.button(data, event);
        // Ends with the button that started it. (No button holds one from the
        // dock, and a press that ends it does not come here: dock_move.rs.)
        if data.dock_move.is_none() && !handle.current_pressed().contains(&self.start_data.button) {
            handle.unset_grab(self, data, event.serial, event.time, true);
            // Let go where it was made: a click in a window that does not answer (T2857).
            if data.stuck_pressed.take().is_some_and(|w| w == self.window) && self.before_first {
                data.soon({
                    let window = self.window.clone();
                    move |state| state.stuck_clicked(&window)
                });
            }
        }
    }

    pass_through!();

    fn start_data(&self) -> &GrabStartData<Comp> {
        &self.start_data
    }

    fn unset(&mut self, data: &mut Comp) {
        if data.grab_window.as_ref() == Some(&self.window) {
            data.grab_window = None;
        }
        data.grab_cursor = None;
        data.dwell_ends();
        data.dialogs_inside(&self.window);
        if data.dock_move.take().is_some() {
            data.dock_changed();
        }
        // A material frozen during the move is made again in the next frame
        // (blur.rs).
        data.schedule_redraw();
    }
}

/// What is left of a drag of data that Escape ended with its button still
/// down (drag.rs): no surface is told of the pointer until the last button
/// is up, so that the button starts nothing and its release goes to nobody,
/// as in the drag itself. The library still counts the button, so the grab
/// takes its release.
pub struct SpentGrab(pub GrabStartData<Comp>);

impl PointerGrab<Comp> for SpentGrab {
    fn motion(
        &mut self,
        data: &mut Comp,
        handle: &mut PointerInnerHandle<'_, Comp>,
        _focus: Option<(crate::app_scale::Under, Point<f64, Logical>)>,
        event: &MotionEvent,
    ) {
        handle.motion(data, None, event);
        // Not what the drag's app set for it.
        data.grab_cursor = Some("default");
    }

    fn button(&mut self, data: &mut Comp, handle: &mut PointerInnerHandle<'_, Comp>, event: &ButtonEvent) {
        handle.button(data, event);
        if handle.current_pressed().is_empty() {
            handle.unset_grab(self, data, event.serial, event.time, true);
        }
    }

    pass_through!();

    fn start_data(&self) -> &GrabStartData<Comp> {
        &self.0
    }

    fn unset(&mut self, data: &mut Comp) {
        data.grab_cursor = None;
    }
}

const TOP: u32 = 1;
const BOTTOM: u32 = 2;
const LEFT: u32 = 4;
const RIGHT: u32 = 8;

/// Where a resize stands, kept on the surface: the last commit after the
/// button is released still moves a window resized by its top or left edge.
#[derive(Clone, Copy, Default)]
enum ResizeState {
    #[default]
    Idle,
    Resizing { edges: u32, initial: Rectangle<i32, Logical> },
    /// Released: until the client commits the state of the last configure
    /// (sent, or held back by the bound of 64: `mode::Awaited`), commits
    /// still keep the opposite edge in place.
    LastCommit { edges: u32, initial: Rectangle<i32, Logical>, until: crate::mode::Awaited },
}

/// A resize of this toplevel is over for good (its window changed mode,
/// unmapped or went): no commit is placed by it any more.
pub fn resize_forget(surface: &WlSurface) {
    with_resize_state(surface, |s| *s = ResizeState::Idle);
}

/// Whether the person is resizing this toplevel, or its last commit of that is still to come.
pub fn is_resizing(surface: &WlSurface) -> bool {
    !matches!(with_resize_state(surface, |s| *s), ResizeState::Idle)
}

fn with_resize_state<T>(surface: &WlSurface, f: impl FnOnce(&mut ResizeState) -> T) -> T {
    with_states(surface, |states| {
        states.data_map.insert_if_missing(RefCell::<ResizeState>::default);
        f(&mut states.data_map.get::<RefCell<ResizeState>>().unwrap().borrow_mut())
    })
}

pub struct ResizeGrab {
    start_data: GrabStartData<Comp>,
    window: Window,
    edges: u32,
    initial: Rectangle<i32, Logical>,
    last_size: Size<i32, Logical>,
    /// Where its moving edges resist lining up (align.rs).
    align: crate::align::Hold,
}

impl ResizeGrab {
    pub fn start(
        start_data: GrabStartData<Comp>,
        window: Window,
        edges: xdg_toplevel::ResizeEdge,
        initial: Rectangle<i32, Logical>,
        pressed: Option<u32>,
    ) -> Self {
        let edges = edges as u32;
        let align = pressed.map_or_else(Default::default, |t| crate::align::Hold::pressed(start_data.location, t));
        let tl = window.toplevel().unwrap();
        // The person chooses a size: a crop from a restore no longer stands.
        crate::mode::crop_clear(&window);
        crate::state::touch(&window);
        with_resize_state(tl.wl_surface(), |s| *s = ResizeState::Resizing { edges, initial });
        tl.with_pending_state(|s| s.states.set(xdg_toplevel::State::Resizing));
        crate::mode::configure(tl, true);
        ResizeGrab { start_data, window, edges, initial, last_size: initial.size, align }
    }

    /// The window's frame, its bar of `bar` points included, at a size: the edges that do not move are
    /// where they were.
    fn frame_at(&self, size: Size<i32, Logical>, bar: i32) -> Rectangle<i32, Logical> {
        let i = self.initial;
        let x = if self.edges & LEFT != 0 { i.loc.x.saturating_add(i.size.w).saturating_sub(size.w) } else { i.loc.x };
        let y = if self.edges & TOP != 0 { i.loc.y.saturating_add(i.size.h).saturating_sub(size.h) } else { i.loc.y };
        Rectangle::new((x, y.saturating_sub(bar)).into(), (size.w, size.h.saturating_add(bar)).into())
    }
}

/// A frame that is resized by `edges`, on the screen `out` with the usable area `room`: the edges that move
/// stop where a move would stop the window (`Comp::mode_reach`), so that its top can always be pressed
/// (T122). The others stay.
fn in_reach(edges: u32, frame: Rectangle<i32, Logical>, out: Rectangle<i32, Logical>, room: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
    let ends = |at: i32, long: i32| (i64::from(at), i64::from(at) + i64::from(long));
    let ((mut x0, mut x1), (mut y0, y1)) = (ends(frame.loc.x, frame.size.w), ends(frame.loc.y, frame.size.h));
    let ((left, right), (top, bottom)) = (ends(out.loc.x, out.size.w), ends(room.loc.y, room.size.h));
    if edges & LEFT != 0 {
        x0 = x0.min(right - crate::mode::MOVE_REACH);
    }
    if edges & RIGHT != 0 {
        x1 = x1.max(left + crate::mode::MOVE_REACH);
    }
    if edges & TOP != 0 {
        y0 = y0.clamp(top, (bottom - crate::mode::MOVE_REACH).max(top));
    }
    let whole = |v: i64| v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
    Rectangle::new((whole(x0), whole(y0)).into(), (whole(x1 - x0).max(0), whole(y1 - y0).max(0)).into())
}

impl PointerGrab<Comp> for ResizeGrab {
    fn motion(
        &mut self,
        data: &mut Comp,
        handle: &mut PointerInnerHandle<'_, Comp>,
        _focus: Option<(crate::app_scale::Under, Point<f64, Logical>)>,
        event: &MotionEvent,
    ) {
        handle.motion(data, None, event);
        // The edge's cursor, wherever the pointer is.
        data.grab_cursor = Some(crate::cursor::for_edges(self.edges));
        // Only a mapped window in `Normal` is resized (a mode change or an
        // unmap ends the grab before this; kept true here too).
        if !self.window.alive()
            || data.space.element_location(&self.window).is_none()
            || crate::mode::mode_of(&self.window) != crate::mode::Mode::Normal
        {
            handle.unset_grab(self, data, event.serial, event.time, true);
            return;
        }
        let mut d = event.location - self.start_data.location;
        let (mut w, mut h) = (self.initial.size.w, self.initial.size.h);
        if self.edges & (LEFT | RIGHT) != 0 {
            if self.edges & LEFT != 0 {
                d.x = -d.x;
            }
            w = (w as f64 + d.x) as i32;
        }
        if self.edges & (TOP | BOTTOM) != 0 {
            if self.edges & TOP != 0 {
                d.y = -d.y;
            }
            h = (h as f64 + d.y) as i32;
        }
        // The moving edges, through the rule of lining up (align.rs): judged
        // on the frame with the size last asked, the opposite edges fixed.
        if let Some(loc) = data.space.element_location(&self.window) {
            let bar = data.align_frame(&self.window, loc).1.y;
            let i = self.initial;
            let (x0, y0) = (i.loc.x as f64, i.loc.y as f64);
            let (x1, y1) = (x0 + i.size.w as f64, y0 + i.size.h as f64);
            let (wf, hf) = (i.size.w as f64 + d.x, i.size.h as f64 + d.y);
            // Each moving edge where the pointer puts it (frame coordinates;
            // an end edge exclusive).
            let want: Point<f64, Logical> = (
                if self.edges & LEFT != 0 { x1 - wf } else { x0 + wf },
                if self.edges & TOP != 0 { y1 - hf - bar as f64 } else { y0 + hf },
            )
                .into();
            let (lw, lh) = (self.last_size.w, self.last_size.h);
            let ax = if self.edges & LEFT != 0 { i.loc.x + i.size.w - lw } else { i.loc.x };
            let ay = if self.edges & TOP != 0 { i.loc.y + i.size.h - lh } else { i.loc.y };
            let now = Rectangle::new((ax, ay - bar).into(), (lw, lh + bar).into());
            let scene = data.align_scene(&self.window);
            let e = crate::align::aligned_edges(
                self.edges,
                want,
                now,
                &scene,
                &data.align,
                &mut self.align,
                event.location,
                (event.time.micros() / 1000) as u32,
                data.align_pass_key(),
            );
            // An edge left where the pointer puts it keeps its size as
            // before; one on a line takes the line's.
            if e.x != want.x {
                w = (if self.edges & LEFT != 0 { x1 - e.x } else { e.x - x0 }).round() as i32;
            }
            if e.y != want.y {
                h = (if self.edges & TOP != 0 { y1 - (e.y + bar as f64) } else { e.y - y0 }).round() as i32;
            }
        }
        let tl = self.window.toplevel().unwrap();
        let (min, max) = with_states(tl.wl_surface(), |states| {
            let mut guard = states.cached_state.get::<SurfaceCachedState>();
            let c = guard.current();
            (c.min_size, c.max_size)
        });
        let (min, max) = crate::app_scale::limits(min, max, crate::app_scale::of(tl.wl_surface()));
        // (Never so small that nothing of it is left to press.)
        let clamp = |v: i32, lo: i32, hi: i32| v.max(lo.max(crate::mode::MOVE_REACH as i32)).min(if hi == 0 { i32::MAX } else { hi });
        let bar = Comp::bar_of(&self.window);
        let mut frame = self.frame_at((clamp(w, min.w, max.w), clamp(h, min.h, max.h)).into(), bar);
        let screen = data.screen_of(frame);
        frame = in_reach(self.edges, frame, data.output_rect(screen), data.place_area(screen));
        self.last_size = (clamp(frame.size.w, min.w, max.w), clamp(frame.size.h.saturating_sub(bar), min.h, max.h)).into();
        let own = crate::app_scale::ask_resized(&self.window, tl, self.last_size);
        tl.with_pending_state(|s| {
            s.states.set(xdg_toplevel::State::Resizing);
            s.size = Some(own);
        });
        crate::mode::configure(tl, true);
    }

    fn button(&mut self, data: &mut Comp, handle: &mut PointerInnerHandle<'_, Comp>, event: &ButtonEvent) {
        handle.button(data, event);
        if handle.current_pressed().contains(&self.start_data.button) {
            return;
        }
        handle.unset_grab(self, data, event.serial, event.time, true);
    }

    pass_through!();

    fn start_data(&self) -> &GrabStartData<Comp> {
        &self.start_data
    }

    /// However the grab ends (released, replaced by another grab, or ended
    /// by a mode change or an unmap), the window leaves the resizing state.
    /// Only a mapped window in `Normal` gets the resize's last size and
    /// configure; otherwise the mode or the next map says what it gets.
    fn unset(&mut self, data: &mut Comp) {
        if data.grab_window.as_ref() == Some(&self.window) {
            data.grab_window = None;
        }
        data.grab_cursor = None;
        let Some(tl) = self.window.toplevel() else { return };
        if !tl.alive() {
            return;
        }
        if data.space.element_location(&self.window).is_none() || crate::mode::mode_of(&self.window) != crate::mode::Mode::Normal {
            tl.with_pending_state(|s| s.states.unset(xdg_toplevel::State::Resizing));
            with_resize_state(tl.wl_surface(), |s| *s = ResizeState::Idle);
            return;
        }
        let own = crate::app_scale::ask_resized(&self.window, tl, self.last_size);
        tl.with_pending_state(|s| {
            s.states.unset(xdg_toplevel::State::Resizing);
            s.size = Some(own);
        });
        let until = crate::mode::Awaited::from_sent(tl, crate::mode::configure(tl, true));
        let (edges, initial) = (self.edges, self.initial);
        with_resize_state(tl.wl_surface(), |s| *s = ResizeState::LastCommit { edges, initial, until });
    }
}

/// On each commit of a toplevel being resized by its top or left edge, keep
/// the opposite edge where it was. Once no resize is under way, whatever size
/// it took, its top can still be pressed (`Comp::reach_again`).
pub fn resize_commit(state: &mut Comp, surface: &WlSurface) {
    let Some(window) = state.windows().find(|w| w.toplevel().is_some_and(|t| t.wl_surface() == surface)).cloned()
    else {
        return;
    };
    let Some(mut loc) = state.space.element_location(&window) else { return };
    let Some(tl) = window.toplevel().cloned() else { return };
    // Only a window still in `Normal` is placed by its resize.
    if crate::mode::mode_of(&window) != crate::mode::Mode::Normal {
        resize_forget(surface);
        return;
    }
    let size = crate::shape::geometry(&window).size;
    let current = with_resize_state(surface, |s| *s);
    let (edges, initial) = match current {
        ResizeState::Idle => return state.reach_again(&window),
        ResizeState::Resizing { edges, initial } => (edges, initial),
        ResizeState::LastCommit { edges, initial, mut until } => {
            // Done once the last configure's state is committed.
            let done = until.reached(&tl);
            with_resize_state(surface, |s| *s = if done { ResizeState::Idle } else { ResizeState::LastCommit { edges, initial, until } });
            (edges, initial)
        }
    };
    let moved = {
        if edges & LEFT != 0 {
            loc.x = initial.loc.x.saturating_add(initial.size.w.saturating_sub(size.w));
        }
        if edges & TOP != 0 {
            loc.y = initial.loc.y.saturating_add(initial.size.h.saturating_sub(size.h));
        }
        edges & (LEFT | TOP) != 0
    };
    if moved {
        state.space.relocate_element(&window, loc);
    }
    state.reach_again(&window);
}

/// Test only (`test_keys_held`): a hold of the keyboard that is no menu's. The
/// keys and the focus stay with the client that has them.
pub struct HeldKeys(pub keyboard::GrabStartData<Comp>);

impl KeyboardGrab<Comp> for HeldKeys {
    fn input(
        &mut self,
        data: &mut Comp,
        handle: &mut KeyboardInnerHandle<'_, Comp>,
        keycode: Keycode,
        state: KeyState,
        modifiers: Option<ModifiersState>,
        serial: Serial,
        time: InputTime,
    ) {
        handle.input(data, keycode, state, modifiers, serial, time);
    }
    fn input_repeat(&mut self, data: &mut Comp, handle: &mut KeyboardInnerHandle<'_, Comp>, keycode: Keycode, serial: Serial, time: InputTime) {
        handle.input_repeat(data, keycode, serial, time);
    }
    fn set_focus(&mut self, data: &mut Comp, handle: &mut KeyboardInnerHandle<'_, Comp>, focus: Option<WlSurface>, serial: Serial) {
        handle.set_focus(data, focus, serial);
    }
    fn start_data(&self) -> &keyboard::GrabStartData<Comp> {
        &self.0
    }
    fn unset(&mut self, _data: &mut Comp) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resized_edge_stops_where_the_top_can_be_pressed() {
        let rect = |x: i32, y: i32, w: i32, h: i32| Rectangle::<i32, Logical>::new((x, y).into(), (w, h).into());
        // A screen to the right of another, with a bar and a dock.
        let (out, room) = (rect(1000, 0, 800, 600), rect(1000, 28, 800, 500));
        let at = |edges: u32, f| in_reach(edges, f, out, room);
        // In reach: as it is.
        assert_eq!(at(TOP | LEFT, rect(1100, 100, 300, 200)), rect(1100, 100, 300, 200));
        // The top, pulled under the bar and pushed behind the dock: the bottom stays.
        assert_eq!(at(TOP, rect(1100, -20, 300, 320)), rect(1100, 28, 300, 272));
        assert_eq!(at(TOP, rect(1100, 510, 300, 190)), rect(1100, 488, 300, 212));
        // The left edge, pushed to the right side: the right edge stays. And the other way round.
        assert_eq!(at(LEFT, rect(1790, 100, 200, 200)), rect(1760, 100, 230, 200));
        assert_eq!(at(RIGHT, rect(800, 100, 210, 200)), rect(800, 100, 240, 200));
        // Edges that do not move are not touched.
        assert_eq!(at(BOTTOM, rect(800, 510, 210, 200)), rect(800, 510, 210, 200));
        // The furthest there is.
        assert_eq!(at(TOP | LEFT, rect(i32::MAX, i32::MAX, i32::MAX, i32::MAX)).loc, Point::from((1760, 488)));
        assert_eq!(at(TOP, rect(1100, i32::MIN, 300, i32::MAX)).loc.y, 28);
    }
}
