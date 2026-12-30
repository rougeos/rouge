//! The one trait every engine is measured behind.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Color {
    #[default]
    Default,
    Indexed(u8),
    Rgb(u8, u8, u8),
}

pub const BOLD: u16 = 1;
pub const ITALIC: u16 = 2;
pub const UNDERLINE: u16 = 4;
pub const INVERSE: u16 = 8;
pub const STRIKE: u16 = 16;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell {
    /// The whole grapheme of the cell; empty for blank and for the second half of a wide one.
    pub text: String,
    pub fg: Color,
    pub bg: Color,
    pub flags: u16,
    /// 0 narrow, 1 wide, 2 the second half of a wide one.
    pub wide: u8,
    pub link: Option<String>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Modes {
    pub bracketed_paste: bool,
    pub mouse: bool,
    pub mouse_sgr: bool,
    /// None when the engine offers no way to read them.
    pub kitty_flags: Option<u8>,
}

pub trait Engine: Sized {
    const NAME: &'static str;
    fn new(cols: usize, rows: usize, scrollback: usize) -> Self;
    fn feed(&mut self, bytes: &[u8]);
    /// What the engine wants written back to the program.
    fn take_replies(&mut self) -> Vec<u8>;
    /// What the program asked to be copied.
    fn take_clipboard(&mut self) -> Vec<String>;
    fn history(&mut self) -> usize;
    /// Row and column, from the top left of the screen.
    fn cursor(&mut self) -> (usize, usize);
    /// `line` 0 is the top of the screen; negative lines are history.
    fn cell(&mut self, line: isize, col: usize) -> Cell;
    /// Screen rows changed since the last call.
    fn changed(&mut self) -> Vec<usize>;
    /// Read the changed rows as a renderer would, then mark them drawn. Returns cells read.
    fn frame(&mut self) -> usize;
    fn resize(&mut self, cols: usize, rows: usize);
    fn modes(&mut self) -> Modes;
    /// Pack idle history, where the engine can.
    fn compress(&mut self) -> bool {
        false
    }
}
