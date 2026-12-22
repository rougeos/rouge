//! Scrolling: one way in for every scroll the seat gets, the input
//! library's and the check's test input alike, so that what a client is
//! sent for a scroll is decided in one place (D200: the compositor owns how
//! far a scroll moves, for every app).
//!
//! What a client is sent is `wl_pointer.axis` in surface points, the
//! protocol's unit: the same as a pointer motion, so a client takes it one
//! for one.

use smithay::{
    backend::input::{Axis, AxisSource, InputTime},
    input::pointer::AxisFrame,
};

use crate::state::Comp;

/// One scroll event as a device reports it. Each array is the horizontal
/// axis, then the vertical one.
pub struct Scroll {
    pub source: AxisSource,
    /// The amount on each axis: for a finger or a continuous source, in the
    /// input library's units (those of a pointer motion), with 0 at the end of
    /// a finger scroll; for a wheel, the library's amount for its clicks.
    pub amount: [Option<f64>; 2],
    /// A wheel's clicks, in 120ths of a click.
    pub v120: [Option<f64>; 2],
    pub time: InputTime,
}

impl Comp {
    /// A scroll from the seat, sent to the client under the pointer as one
    /// axis frame.
    pub fn scroll_input(&mut self, s: Scroll) {
        let mut frame = AxisFrame::new(s.time).source(s.source);
        let finger = matches!(s.source, AxisSource::Finger | AxisSource::Continuous);
        for (i, axis) in [Axis::Horizontal, Axis::Vertical].into_iter().enumerate() {
            if let Some(v) = s.amount[i] {
                // Fingers lifted: libinput's zero is the stop.
                if finger && v == 0.0 {
                    frame = frame.stop(axis);
                    continue;
                }
                frame = frame.value(axis, v);
                if let Some(d) = s.v120[i] {
                    frame = frame.v120(axis, d as i32);
                }
            } else if let Some(d) = s.v120[i] {
                frame = frame.value(axis, d * 15.0 / 120.0).v120(axis, d as i32);
            }
        }
        let pointer = self.seat.get_pointer().unwrap();
        pointer.axis(self, frame);
        pointer.frame(self);
    }
}
