//! A window moved or resized by the client's own request (xdg_toplevel's
//! move and resize, made from a button press on its own title bar or edge).
//!
//! After Smithay's `smallvil` example (`grabs/`, MIT, Copyright (c) 2017
//! Victor Berger and Smithay contributors), reduced.

use std::cell::RefCell;

use smithay::{
    desktop::Window,
    input::{
        Seat,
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
            focus: Option<(WlSurface, Point<f64, Logical>)>,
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
}

impl MoveGrab {
    pub fn new(start_data: GrabStartData<Comp>, window: Window, initial: Point<i32, Logical>) -> Self {
        let take_out_first = crate::mode::mode_of(&window) != crate::mode::Mode::Normal;
        MoveGrab { start_data, window, initial, take_out_first, before_first: true }
    }
}

impl PointerGrab<Comp> for MoveGrab {
    fn motion(
        &mut self,
        data: &mut Comp,
        handle: &mut PointerInnerHandle<'_, Comp>,
        _focus: Option<(WlSurface, Point<f64, Logical>)>,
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
        let delta = event.location - self.start_data.location;
        if self.before_first {
            if delta.x.abs() + delta.y.abs() < 4.0 {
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
        let loc = data.mode_reach(&self.window, (self.initial.to_f64() + delta).to_i32_round());
        data.space.relocate_element(&self.window, loc);
        crate::state::touch(&self.window);
        data.schedule_redraw();
    }

    fn button(&mut self, data: &mut Comp, handle: &mut PointerInnerHandle<'_, Comp>, event: &ButtonEvent) {
        handle.button(data, event);
        // Ends with the button that started it.
        if !handle.current_pressed().contains(&self.start_data.button) {
            handle.unset_grab(self, data, event.serial, event.time, true);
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
        // A material frozen during the move is made again in the next frame
        // (blur.rs).
        data.schedule_redraw();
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
}

impl ResizeGrab {
    pub fn start(
        start_data: GrabStartData<Comp>,
        window: Window,
        edges: xdg_toplevel::ResizeEdge,
        initial: Rectangle<i32, Logical>,
    ) -> Self {
        let edges = edges as u32;
        let tl = window.toplevel().unwrap();
        // The person chooses a size: a crop from a restore no longer stands.
        crate::mode::crop_clear(&window);
        crate::state::touch(&window);
        with_resize_state(tl.wl_surface(), |s| *s = ResizeState::Resizing { edges, initial });
        tl.with_pending_state(|s| s.states.set(xdg_toplevel::State::Resizing));
        crate::mode::configure(tl, true);
        ResizeGrab { start_data, window, edges, initial, last_size: initial.size }
    }
}

impl PointerGrab<Comp> for ResizeGrab {
    fn motion(
        &mut self,
        data: &mut Comp,
        handle: &mut PointerInnerHandle<'_, Comp>,
        _focus: Option<(WlSurface, Point<f64, Logical>)>,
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
        let tl = self.window.toplevel().unwrap();
        let (min, max) = with_states(tl.wl_surface(), |states| {
            let mut guard = states.cached_state.get::<SurfaceCachedState>();
            let c = guard.current();
            (c.min_size, c.max_size)
        });
        let clamp = |v: i32, lo: i32, hi: i32| v.max(lo.max(1)).min(if hi == 0 { i32::MAX } else { hi });
        self.last_size = (clamp(w, min.w, max.w), clamp(h, min.h, max.h)).into();
        tl.with_pending_state(|s| {
            s.states.set(xdg_toplevel::State::Resizing);
            s.size = Some(self.last_size);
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
        tl.with_pending_state(|s| {
            s.states.unset(xdg_toplevel::State::Resizing);
            s.size = Some(self.last_size);
        });
        let until = crate::mode::Awaited::from_sent(tl, crate::mode::configure(tl, true));
        let (edges, initial) = (self.edges, self.initial);
        with_resize_state(tl.wl_surface(), |s| *s = ResizeState::LastCommit { edges, initial, until });
    }
}

/// On each commit of a toplevel being resized by its top or left edge, keep
/// the opposite edge where it was.
pub fn resize_commit(state: &mut Comp, surface: &WlSurface) {
    let Some(window) = state.space.elements().find(|w| w.toplevel().is_some_and(|t| t.wl_surface() == surface)).cloned()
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
        ResizeState::Idle => return,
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
}
