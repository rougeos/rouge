//! No engine: what the harness itself costs, subtracted from the size.
use crate::engine::*;

pub struct Null(Vec<u8>);

impl Engine for Null {
    const NAME: &'static str = "none";
    fn new(_: usize, _: usize, _: usize) -> Self {
        Null(Vec::new())
    }
    fn feed(&mut self, b: &[u8]) {
        if let Some(x) = b.first() {
            self.0 = vec![*x];
        }
    }
    fn take_replies(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.0)
    }
    fn take_clipboard(&mut self) -> Vec<String> {
        Vec::new()
    }
    fn history(&mut self) -> usize {
        0
    }
    fn cursor(&mut self) -> (usize, usize) {
        (0, 0)
    }
    fn cell(&mut self, _: isize, _: usize) -> Cell {
        Cell::default()
    }
    fn changed(&mut self) -> Vec<usize> {
        Vec::new()
    }
    fn frame(&mut self) -> usize {
        0
    }
    fn resize(&mut self, _: usize, _: usize) {}
    fn modes(&mut self) -> Modes {
        Modes::default()
    }
}
