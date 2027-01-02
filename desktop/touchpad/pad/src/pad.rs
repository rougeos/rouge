use crate::{Description, Event, Fact, Frame, Settings};

/// One touchpad's fingers, frame by frame.
pub struct Pad {}

impl Pad {
    pub fn new(_description: &Description, _settings: Settings) -> Pad {
        Pad {}
    }

    /// One whole frame, its own time in microseconds; what it made is added
    /// to `out`.
    pub fn frame(&mut self, _frame: &Frame, _out: &mut Vec<Event>) {}

    /// Time passed with no frame.
    pub fn tick(&mut self, _now_us: u64, _out: &mut Vec<Event>) {}

    /// When it wants a tick, if nothing comes before.
    pub fn wake_at(&self) -> Option<u64> {
        None
    }

    pub fn fact(&mut self, _fact: Fact, _now_us: u64, _out: &mut Vec<Event>) {}

    /// A pause, sleep or a hand-over: everything in progress is ended, and
    /// the state is empty.
    pub fn end(&mut self, _now_us: u64, _out: &mut Vec<Event>) {}
}
