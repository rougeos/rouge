//! What a terminal engine is to the control. An engine reads the bytes a program printed and
//! keeps the screen they make; the control draws it and takes the keys. Nothing here names an
//! engine, and nothing outside the one that implements [`Engine`] may.

use std::hash::{Hash, Hasher};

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
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Row {
    cells: Vec<Cell>,
    text: String,
    /// The line runs on into the next row.
    pub is_wrapped: bool,
    /// The first and last selected column, both included.
    pub selected: Option<(u16, u16)>,
}

// By hand, so that `clone_from` fills the buffers a row already has.
impl Clone for Row {
    fn clone(&self) -> Self {
        Row { cells: self.cells.clone(), text: self.text.clone(), is_wrapped: self.is_wrapped, selected: self.selected }
    }

    fn clone_from(&mut self, from: &Self) {
        self.cells.clone_from(&from.cells);
        self.text.clone_from(&from.text);
        self.is_wrapped = from.is_wrapped;
        self.selected = from.selected;
    }
}

impl Cell {
    /// All that a cell holds, in one number.
    fn packed(&self) -> u128 {
        let ink = |ink: Ink| -> u128 {
            match ink {
                Ink::Default => 0,
                Ink::Indexed(n) => 1 << 24 | u128::from(n),
                Ink::Rgb(r, g, b) => 2 << 24 | u128::from(r) << 16 | u128::from(g) << 8 | u128::from(b),
            }
        };
        let s = &self.style;
        let flags = [s.is_bold, s.is_italic, s.is_dim, s.is_inverse, s.is_struck, s.is_hidden].iter().fold(0, |all, &is| all << 1 | u128::from(is));
        u128::from(self.end) | u128::from(self.width & 3) << 32 | (s.underline as u128) << 34 | flags << 37 | ink(s.fg) << 43 | ink(s.bg) << 69 | ink(s.underline_ink) << 95
    }
}

// By hand, and in long runs of bytes: a screen hashes rows as it draws, and field by field costs
// several times as much.
impl Hash for Row {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let mut run = [0; 1024];
        for cells in self.cells.chunks(run.len() / 16) {
            for (into, cell) in run.as_chunks_mut::<16>().0.iter_mut().zip(cells) {
                into.copy_from_slice(&cell.packed().to_le_bytes());
            }
            state.write(&run[..cells.len() * 16]);
        }
        self.text.hash(state);
        (self.is_wrapped, self.selected).hash(state);
    }
}

impl Row {
    pub fn clear(&mut self) {
        self.cells.clear();
        self.text.clear();
        self.is_wrapped = false;
        self.selected = None;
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
    /// On the alternate screen the wheel types arrows.
    pub is_alternate_scroll: bool,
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

/// Modifier keys, as held. `meta` is the logo key (Command on a Mac).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyMods {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

/// A key that types no letter of its own, or a letter's key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyName {
    /// The letter the key types with Shift as held, such as `a`, `A` or `%`.
    Char(char),
    Enter,
    Tab,
    Backspace,
    Escape,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    Up,
    Down,
    Left,
    Right,
    /// F1 to F24.
    Function(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyPress {
    pub key: KeyName,
    pub mods: KeyMods,
    /// Held down and said again.
    pub is_repeat: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer {
    Press,
    Release,
    Motion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Middle,
    Right,
    WheelUp,
    WheelDown,
    WheelLeft,
    WheelRight,
}

/// The pointer over a cell of the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseEvent {
    pub action: Pointer,
    /// The button that changed, or the one held while moving.
    pub button: Option<Button>,
    pub column: u16,
    pub row: u16,
    pub mods: KeyMods,
}

/// What a selection grows by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Cell,
    Word,
    Line,
}

/// A change of the selection. Columns and rows are of the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Select {
    /// A new one begins here. With [`Unit::Cell`] nothing is selected until it is extended.
    Start { column: u16, row: u16, unit: Unit },
    /// Its other end moves here.
    Extend { column: u16, row: u16 },
    All,
    Clear,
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

    // What a person does with it. An engine that is no terminal emulator (the stand-in) leaves
    // these as they are: it sends nothing and selects nothing.

    /// The bytes that a key sends to the program, as its modes ask; empty for none.
    fn key(&mut self, _press: KeyPress) -> Vec<u8> {
        Vec::new()
    }
    /// The bytes of a paste: marked where the program asked for that, and with nothing in it
    /// that could end the mark. Where nothing marks it, it is as typed keys: no control character
    /// but tab and the line breaks, and a carriage return with a line feed is one break.
    fn paste(&mut self, _text: &str) -> Vec<u8> {
        Vec::new()
    }
    /// A mouse report; empty when the program asked for none of this kind.
    fn mouse(&mut self, _event: MouseEvent) -> Vec<u8> {
        Vec::new()
    }
    /// The keyboard came or went, if the program asked to hear.
    fn focus(&mut self, _has_keyboard: bool) -> Vec<u8> {
        Vec::new()
    }
    /// The changed rows are given by the next `read_changes`.
    fn select(&mut self, _select: Select) {}
    /// Whether anything is selected.
    fn has_selection(&self) -> bool {
        false
    }
    /// The selected text, wrapped lines joined; `None` with nothing selected or more than can
    /// be held.
    fn selected_text(&mut self) -> Option<String> {
        None
    }
    /// The address of the link that the program put on this cell of the view.
    fn link_at(&mut self, _column: u16, _row: u16) -> Option<String> {
        None
    }
}
