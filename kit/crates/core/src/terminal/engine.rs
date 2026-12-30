//! What a terminal engine is to the control. An engine reads the bytes a program printed and
//! keeps the screen they make; the control draws it and takes the keys. Nothing here names an
//! engine, and nothing outside the one that implements [`Engine`] may.

/// Columns and rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub columns: u16,
    pub rows: u16,
}

impl Size {
    /// The smallest a terminal is ever made.
    pub const LEAST: Size = Size {
        columns: 2,
        rows: 1,
    };

    pub fn at_least(self) -> Size {
        Size {
            columns: self.columns.max(Self::LEAST.columns),
            rows: self.rows.max(Self::LEAST.rows),
        }
    }
}

/// Where the bytes come from: the program now, or its history said again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Live,
    /// Draw only: nothing is answered, copied or rung.
    Replay,
}

/// A color as the program asked for it. Which color it is on screen is the theme's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ink {
    /// The text's, or the background's.
    #[default]
    Default,
    /// One of 256: 0 to 15 are the theme's, the rest a fixed cube and grays.
    Indexed(u8),
    Rgb(u8, u8, u8),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Underline {
    #[default]
    None,
    Single,
    Double,
    Curly,
    Dotted,
    Dashed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellStyle {
    pub fg: Ink,
    pub bg: Ink,
    /// The underline's own color; [`Ink::Default`] is the text's.
    pub underline_ink: Ink,
    pub underline: Underline,
    pub is_bold: bool,
    pub is_italic: bool,
    pub is_dim: bool,
    pub is_inverse: bool,
    pub is_struck: bool,
    pub is_hidden: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    /// One letter as a person sees it, with its combining marks. Empty for a blank.
    pub text: String,
    /// 1, 2 for a wide letter, or 0 for the column a wide letter covers.
    pub width: u8,
    pub style: CellStyle,
}

impl Default for Cell {
    fn default() -> Self {
        Cell {
            text: String::new(),
            width: 1,
            style: CellStyle::default(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    /// One per column.
    pub cells: Vec<Cell>,
    /// The line runs on into the next row.
    pub is_wrapped: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CursorShape {
    #[default]
    Block,
    Bar,
    Underline,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CursorState {
    pub column: u16,
    /// On the screen, from its top.
    pub row: u16,
    pub shape: CursorShape,
    pub is_visible: bool,
}

/// What the program asked of the keyboard and mouse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modes {
    pub is_bracketed_paste: bool,
    pub is_alternate_screen: bool,
    pub is_application_cursor: bool,
    pub is_application_keypad: bool,
    pub is_focus_reporting: bool,
    pub is_mouse_reporting: bool,
}

/// What bytes did besides changing the screen. Of [`Source::Replay`] only the title is set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Effects {
    /// Answers to the program's questions, to be sent back to it.
    pub replies: Vec<u8>,
    /// Text the program put on the clipboard.
    pub copy: Option<String>,
    pub title: Option<String>,
    pub has_bell: bool,
}

/// Which screen rows changed since last asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Damage {
    All,
    /// Screen rows, from the top.
    Rows(Vec<u16>),
}

/// A terminal engine. Rows are counted from the oldest of the history: `0..history_length()` are
/// the history, then come the screen's.
pub trait Engine: Send {
    fn feed(&mut self, bytes: &[u8], source: Source) -> Effects;
    fn resize(&mut self, size: Size);
    fn size(&self) -> Size;
    /// As new, at the size it has.
    fn reset(&mut self);
    fn take_damage(&mut self) -> Damage;
    fn row(&self, index: usize) -> Row;
    fn history_length(&self) -> usize;
    fn set_history_limit(&mut self, rows: usize);
    fn clear_history(&mut self);
    fn cursor(&self) -> CursorState;
    fn modes(&self) -> Modes;
}
