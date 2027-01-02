//! The picture of what is dragged: the icon surface of
//! `wl_data_device.start_drag`, drawn under the pointer (render.rs).
//!
//! - It is kept from the moment the drag is allowed to its end (a drop, or
//!   any other end of the pointer's grab), and never without a drag.
//! - Its top left is at the pointer as the drag begins, moved by the app's
//!   `wl_surface.offset` at each commit from then on; the offsets add up.
//! - An app that destroys its data source cancels its drag (the protocol's
//!   words; a toolkit does so at Escape). The library does not end the grab
//!   for that, so `drag_follow` does.
//! - One begun from inside an open menu takes the pointer from that menu's grab, which
//!   takes it back after (menus.rs, `drag_asked`).
//! - Escape ends it too, whoever began it (`drag_escape`). The key is the
//!   compositor's then: no client is sent its press or its release.

use smithay::{
    input::pointer::{Focus, GrabStartData},
    reexports::wayland_server::protocol::{wl_data_source::WlDataSource, wl_surface::WlSurface},
    utils::{IsAlive, Logical, Point, SERIAL_COUNTER},
    wayland::compositor::{SurfaceAttributes, with_states},
};

use crate::{grabs::SpentGrab, state::Comp};

/// The drag in progress.
pub struct Drag {
    /// The app's picture of it, if it gave one.
    pub icon: Option<WlSurface>,
    /// The picture's top left from the pointer, in the app's points.
    pub offset: Point<i32, Logical>,
    /// What is dragged; none for a drag within one app.
    pub source: Option<WlDataSource>,
    /// What is read of it (held.rs).
    pub reads: std::sync::Arc<crate::held::Reads>,
}

impl Comp {
    /// The picture of the drag in progress, while its surface lives.
    pub fn drag_icon(&self) -> Option<&WlSurface> {
        self.drag.as_ref()?.icon.as_ref().filter(|i| i.alive())
    }

    /// A commit of the drag's picture moves it by its offset.
    pub fn drag_commit(&mut self, surface: &WlSurface) {
        let Some(drag) = self.drag.as_mut().filter(|d| d.icon.as_ref() == Some(surface)) else { return };
        let delta = with_states(surface, |s| s.cached_state.get::<SurfaceAttributes>().current().buffer_delta.take());
        if let Some(d) = delta {
            drag.offset = crate::numbers::moved(drag.offset, d);
        }
    }

    /// Whether what is dragged has a source: not a drag within one app.
    pub fn is_dragging_from_a_source(&self) -> bool {
        self.drag.as_ref().is_some_and(|d| d.source.is_some())
    }

    /// The grab is over, however it ended.
    pub fn drag_ended(&mut self) {
        self.drag = None;
        self.schedule_redraw();
    }

    /// Escape ends the drag, as on the Mac (T1523): cancelled, so the source
    /// is told so, the window under the pointer has its leave and no drop,
    /// and the picture goes (`DndGrabHandler::cancelled`). Never from inside
    /// a grab.
    pub fn drag_escape(&mut self) {
        let pointer = self.seat.get_pointer().unwrap();
        // A new serial: the press's begins no other drag (the library takes
        // one for the grab's serial alone).
        let serial = SERIAL_COUNTER.next_serial();
        match self.buttons_down.first() {
            // Taking the grab ends the drag's.
            Some(&button) => {
                let start = GrabStartData { focus: None, button, location: pointer.current_location() };
                pointer.set_grab(self, SpentGrab(start), serial, Focus::Clear);
            }
            None => pointer.unset_grab(self, serial, smithay::backend::input::InputTime::now()),
        }
        self.pointer_recheck = true;
    }

    /// From the loop's pass: a drag whose source is gone is cancelled. Never
    /// from inside a grab.
    pub fn drag_follow(&mut self) {
        if !self.drag.as_ref().is_some_and(|d| d.source.as_ref().is_some_and(|s| !s.alive())) {
            return;
        }
        // (A drag is kept only while the pointer's grab is its own.)
        let pointer = self.seat.get_pointer().unwrap();
        pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), smithay::backend::input::InputTime::now());
        // The window under the pointer gets it back.
        self.pointer_recheck = true;
    }
}
