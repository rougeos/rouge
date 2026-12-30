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

/// A color as the program asked for it. Which color it is on screen is the theme's ([`super::palette`]).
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

/// One column of a row. Its letter is in [`Row`]'s one string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    /// Where its letter ends in the row's text.
    end: u32,
    /// 1, 2 for a wide letter, or 0 for the column a wide letter covers.
    pub width: u8,
    pub style: CellStyle,
}

/// A row as an engine hands it over: a cell a column, and the letters of all of them in one
/// string, so that reading a row allocates nothing once the buffers have grown. The reader owns
/// it and an engine fills it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    cells: Vec<Cell>,
    text: String,
    /// The line runs on into the next row.
    pub is_wrapped: bool,
}

impl Row {
    pub fn clear(&mut self) {
        self.cells.clear();
        self.text.clear();
        self.is_wrapped = false;
    }

    /// The next column. `letter` is one letter as a person sees it, with its combining marks:
    /// nothing for a blank or a covered column.
    pub fn push(&mut self, letter: impl IntoIterator<Item = char>, width: u8, style: CellStyle) {
        self.text.extend(letter);
        self.cells.push(Cell { end: self.text.len() as u32, width, style });
    }

    /// Each column's cell with its letter.
    pub fn cells(&self) -> impl Iterator<Item = (&str, &Cell)> {
        let mut from = 0;
        self.cells.iter().map(move |cell| {
            let letter = &self.text[from..cell.end as usize];
            from = cell.end as usize;
            (letter, cell)
        })
    }

    /// The row's letters, blanks as spaces, those at the end cut.
    pub fn line(&self) -> String {
        let line: String = self.cells().filter(|(_, c)| c.width > 0).map(|(t, _)| if t.is_empty() { " " } else { t }).collect();
        line.trim_end().to_owned()
    }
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

/// A terminal engine.
///
/// What is drawn is its **view**: as many rows as the screen has, at the bottom unless scrolled
/// into the history. The engine holds the scroll position and knows which rows of the view
/// changed. Lines, for copying and reading, are counted from the oldest of the history:
/// `0..history_length()` are the history, then come the screen's.
pub trait Engine: Send {
    fn feed(&mut self, bytes: &[u8], source: Source) -> Effects;
    fn resize(&mut self, size: Size);
    fn size(&self) -> Size;
    /// As new, at the size it has.
    fn reset(&mut self);
    /// Gives each row of the view that changed since the last call, top first: all of them after
    /// whatever moves every row (a new size, a scroll, a reset). `row` is filled anew for each,
    /// with a cell for every column.
    fn read_changes(&mut self, row: &mut Row, changed: &mut dyn FnMut(u16, &Row));
    /// Every row of the view counts as changed: for one that has not drawn it before.
    fn damage_all(&mut self);
    /// The view up (positive) or down by rows, within the history.
    fn scroll(&mut self, rows: isize);
    /// How many rows above the bottom the view is.
    fn scrolled(&self) -> usize;
    /// One line's letters, and whether it runs on into the next. Not the drawing's path: it may
    /// be slow.
    fn line(&self, index: usize) -> (String, bool);
    fn history_length(&self) -> usize;
    fn set_history_limit(&mut self, rows: usize);
    fn clear_history(&mut self);
    /// The cursor in the view; not visible while the view is scrolled away from it.
    fn cursor(&self) -> CursorState;
    fn modes(&self) -> Modes;
}
