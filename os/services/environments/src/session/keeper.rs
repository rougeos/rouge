//! A session as its holder keeps it, apart from any file or process: who is
//! attached, what each is owed, and the size in force.

use crate::frame;
use crate::screen::Screen;
use std::collections::BTreeMap;

/// What may wait for one window. One that lets more wait is dropped, and
/// attaches again.
pub const WAITING: usize = 8 << 20;

struct Window {
    out: Vec<u8>,
    size: (u16, u16),
    /// When it was last typed in; 0 never.
    typed: u64,
}

pub struct Keeper {
    windows: BTreeMap<u64, Window>,
    size: (u16, u16),
    screen: Screen,
    keys: u64,
}

impl Keeper {
    pub fn new(rows: u16, columns: u16, screen: Screen) -> Keeper {
        Keeper { windows: BTreeMap::new(), size: (rows, columns), screen, keys: 0 }
    }

    /// The size in force.
    pub fn size(&self) -> (u16, u16) {
        self.size
    }

    pub fn windows(&self) -> usize {
        self.windows.len()
    }

    pub fn attached(&self, window: u64) -> bool {
        self.windows.contains_key(&window)
    }

    /// Gives the size in force, the replay, its end, and from then on what
    /// comes. A window that is alone sets the size.
    pub fn attach(&mut self, window: u64, rows: u16, columns: u16) {
        self.windows.remove(&window);
        if self.windows.is_empty() {
            self.size = (rows, columns);
        }
        let mut out = Vec::new();
        frame::put(&mut out, frame::IN_FORCE, &frame::size(self.size.0, self.size.1));
        for part in self.screen.replay().chunks(1 << 16) {
            frame::put(&mut out, frame::OUTPUT, part);
        }
        frame::put(&mut out, frame::REPLAYED, &[]);
        self.windows.insert(window, Window { out, size: (rows, columns), typed: 0 });
    }

    /// The window whose size counts: the last typed in, and until anybody has
    /// typed, the one that has been there longest.
    fn settle(&mut self) {
        let ruler = self
            .windows
            .iter()
            .max_by_key(|(id, window)| (window.typed, std::cmp::Reverse(**id)));
        let Some(size) = ruler.map(|(_, window)| window.size) else { return };
        if size != self.size {
            self.size = size;
            self.tell(frame::IN_FORCE, &frame::size(size.0, size.1));
        }
    }

    pub fn want(&mut self, window: u64, rows: u16, columns: u16) {
        if let Some(window) = self.windows.get_mut(&window) {
            window.size = (rows, columns);
            self.settle();
        }
    }

    pub fn typed(&mut self, window: u64) {
        if let Some(window) = self.windows.get_mut(&window) {
            self.keys += 1;
            window.typed = self.keys;
            self.settle();
        }
    }

    pub fn detach(&mut self, window: u64) {
        if self.windows.remove(&window).is_some() {
            self.settle();
        }
    }

    /// One frame to every window; one that has let too much wait goes.
    fn tell(&mut self, kind: u8, payload: &[u8]) {
        let before = self.windows.len();
        self.windows.retain(|_, window| {
            frame::put(&mut window.out, kind, payload);
            window.out.len() <= WAITING
        });
        if self.windows.len() != before {
            self.settle();
        }
    }

    pub fn output(&mut self, bytes: &[u8]) {
        self.screen.push(bytes);
        for part in bytes.chunks(1 << 16) {
            self.tell(frame::OUTPUT, part);
        }
    }

    pub fn ended(&mut self, status: u32) {
        self.tell(frame::ENDED, &status.to_le_bytes());
    }

    /// What waits to be written to a window.
    pub fn waiting(&mut self, window: u64) -> Option<&mut Vec<u8>> {
        self.windows.get_mut(&window).map(|w| &mut w.out)
    }

    pub fn needs_redraw(&self) -> bool {
        self.screen.needs_redraw()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::{self, Reader};

    fn keeper() -> Keeper {
        Keeper::new(24, 80, Screen::new(crate::screen::HISTORY, crate::screen::FULL))
    }

    /// The frames that a window has been given since the last look.
    fn heard(keeper: &mut Keeper, window: u64) -> Vec<(u8, Vec<u8>)> {
        let bytes = std::mem::take(keeper.waiting(window).expect("a window"));
        let mut reader = Reader::default();
        reader.push(&bytes);
        std::iter::from_fn(|| reader.next().unwrap()).collect()
    }

    fn sized(rows: u16, columns: u16) -> (u8, Vec<u8>) {
        (frame::IN_FORCE, frame::size(rows, columns).to_vec())
    }

    fn out(text: &str) -> (u8, Vec<u8>) {
        (frame::OUTPUT, text.as_bytes().to_vec())
    }

    #[test]
    fn a_window_hears_the_size_then_the_replay_then_its_end_then_what_comes() {
        let mut k = keeper();
        k.output(b"before");
        k.attach(1, 30, 100);
        assert_eq!(heard(&mut k, 1), [sized(30, 100), out("before"), (frame::REPLAYED, vec![])]);
        k.output(b"after");
        assert_eq!(heard(&mut k, 1), [out("after")]);
        // Nothing before: the end is marked all the same.
        let mut k = keeper();
        k.attach(1, 24, 80);
        assert_eq!(heard(&mut k, 1), [sized(24, 80), (frame::REPLAYED, vec![])]);
    }

    #[test]
    fn a_window_goes_and_another_gets_what_was_written_meanwhile() {
        let mut k = keeper();
        k.attach(1, 24, 80);
        k.output(b"one ");
        k.detach(1);
        assert_eq!(k.windows(), 0);
        assert!(k.waiting(1).is_none());
        k.output(b"two");
        k.attach(2, 24, 80);
        assert_eq!(heard(&mut k, 2), [sized(24, 80), out("one two"), (frame::REPLAYED, vec![])]);
    }

    #[test]
    fn the_last_typed_in_sets_the_size_and_all_are_told() {
        let mut k = keeper();
        k.attach(1, 24, 80);
        k.attach(2, 50, 200);
        // Looking is not typing.
        assert_eq!(k.size(), (24, 80));
        assert_eq!(heard(&mut k, 2)[0], sized(24, 80));
        heard(&mut k, 1);
        k.typed(2);
        assert_eq!(k.size(), (50, 200));
        assert_eq!((heard(&mut k, 1), heard(&mut k, 2)), (vec![sized(50, 200)], vec![sized(50, 200)]));
        // The other one's new size waits until it is typed in.
        k.want(1, 25, 90);
        assert_eq!(k.size(), (50, 200));
        k.want(2, 51, 201);
        assert_eq!(k.size(), (51, 201));
        heard(&mut k, 1);
        k.typed(1);
        assert_eq!(k.size(), (25, 90));
        // The one that goes leaves the size to the one left.
        k.typed(2);
        heard(&mut k, 1);
        k.detach(2);
        assert_eq!(k.size(), (25, 90));
        assert_eq!(heard(&mut k, 1), [sized(25, 90)]);
    }

    #[test]
    fn a_window_that_stops_reading_is_dropped_and_the_others_go_on() {
        let mut k = keeper();
        k.attach(1, 24, 80);
        k.attach(2, 24, 80);
        for _ in 0..200 {
            k.output(&[b'x'; 100_000]);
            heard(&mut k, 2);
        }
        assert!(!k.attached(1) && k.attached(2));
        assert_eq!(k.windows(), 1);
        k.attach(3, 24, 80);
        assert_eq!(heard(&mut k, 3).last().unwrap().0, frame::REPLAYED);
    }

    #[test]
    fn every_window_hears_that_the_program_ended() {
        let mut k = keeper();
        k.attach(1, 24, 80);
        heard(&mut k, 1);
        k.ended(0x0100);
        assert_eq!(heard(&mut k, 1), [(frame::ENDED, 0x0100u32.to_le_bytes().to_vec())]);
    }
}
