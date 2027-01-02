//! A scripted engine, for the control's tests and canvas while the real one is chosen. It is not a
//! terminal emulator and reads no escape codes. What it is fed is a script, one instruction a line
//! (`\n`); a line cut in two by two feeds is kept until it ends. Unknown lines do nothing.
//!
//! | Line | Does |
//! | --- | --- |
//! | `p TEXT` | prints TEXT at the cursor, wrapping at the last column |
//! | `n` | a new line: the cursor to the start of the next row, scrolling into the history |
//! | `m COLUMN ROW` | moves the cursor |
//! | `s WORDS` | the style from now on: `bold italic dim inverse struck hidden`, `fg=N bg=N ul=N` (an index, or `#rrggbb`), `under=single\|double\|curly\|dotted\|dashed`. `s` alone takes all away |
//! | `cursor block\|bar\|underline\|hidden` | the cursor |
//! | `mode paste on\|off` | bracketed paste |
//! | `mode mouse on\|off` | the mouse is the program's: a press and a release say `mouse press right COLUMN ROW\n` |
//! | `q` | asks a question: the reply is `answer\n` |
//! | `y TEXT` | puts TEXT on the clipboard |
//! | `t TEXT` | the title |
//! | `b` | the bell |
//! | `clear` | an empty screen, the cursor at the top |
//!
//! A key says `key ctrl+w\n`: the modifiers held (`ctrl`, `alt`, `shift`, in that order), then the key,
//! so that a check sees which keys reach the program.
//!
//! A paste says `paste TEXT\n`. It draws no selection. It says that something is selected after Select
//! All and after a drag, and what is copied of it is the word `selected`.

use std::collections::VecDeque;

use super::engine::{Button, CellStyle, CursorShape, CursorState, Effects, Engine, Ink, KeyName, KeyPress, Modes, MouseEvent, Pointer, Row, Select, Size, Source, Underline};

#[derive(Clone)]
struct Cell {
    text: String,
    width: u8,
    style: CellStyle,
}

impl Default for Cell {
    fn default() -> Self {
        Cell { text: String::new(), width: 1, style: CellStyle::default() }
    }
}

struct Line {
    cells: Vec<Cell>,
    is_wrapped: bool,
}

pub struct StandIn {
    size: Size,
    screen: Vec<Line>,
    history: VecDeque<Line>,
    /// How far the view is above the bottom.
    scrolled: usize,
    limit: usize,
    cursor: CursorState,
    style: CellStyle,
    modes: Modes,
    is_selected: bool,
    unread: Vec<u8>,
    damaged: Vec<bool>,
    is_all_damaged: bool,
}

const HISTORY: usize = 10_000;

fn blank(columns: u16) -> Line {
    Line { cells: vec![Cell::default(); usize::from(columns)], is_wrapped: false }
}

/// Takes no column of its own.
fn is_combining(c: char) -> bool {
    matches!(u32::from(c), 0x0300..=0x036F | 0x0591..=0x05BD | 0x0610..=0x061A | 0x064B..=0x065F | 0x0E31 | 0x0E34..=0x0E3A | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x200B..=0x200D | 0x20D0..=0x20FF | 0x3099..=0x309A | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F | 0x1F3FB..=0x1F3FF | 0xE0020..=0xE007F)
}

/// Takes two columns (enough of Unicode's East Asian Width for what the tests print).
fn is_wide(c: char) -> bool {
    matches!(u32::from(c), 0x1100..=0x115F | 0x2E80..=0x303E | 0x3041..=0x33FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xA000..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x1F300..=0x1F64F | 0x1F900..=0x1F9FF | 0x20000..=0x3FFFD)
}

fn ink(word: &str) -> Option<Ink> {
    if let Some(hex) = word.strip_prefix('#') {
        let n = u32::from_str_radix(hex, 16)
            .ok()
            .filter(|_| hex.len() == 6)?;
        return Some(Ink::Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8));
    }
    word.parse().ok().map(Ink::Indexed)
}

impl StandIn {
    pub fn new(size: Size) -> Self {
        let size = size.at_least();
        StandIn {
            size,
            screen: (0..size.rows).map(|_| blank(size.columns)).collect(),
            history: VecDeque::new(),
            scrolled: 0,
            limit: HISTORY,
            cursor: CursorState {
                is_visible: true,
                ..CursorState::default()
            },
            style: CellStyle::default(),
            modes: Modes::default(),
            is_selected: false,
            unread: Vec::new(),
            damaged: vec![false; usize::from(size.rows)],
            is_all_damaged: true,
        }
    }

    fn damage(&mut self, row: u16) {
        if let Some(d) = self.damaged.get_mut(usize::from(row)) {
            *d = true;
        }
    }

    fn new_line(&mut self, is_wrapped: bool) {
        let row = usize::from(self.cursor.row);
        self.screen[row].is_wrapped = is_wrapped;
        self.cursor.column = 0;
        if self.cursor.row + 1 < self.size.rows {
            self.cursor.row += 1;
            return;
        }
        let top = self.screen.remove(0);
        self.history.push_back(top);
        while self.history.len() > self.limit {
            self.history.pop_front();
        }
        self.screen.push(blank(self.size.columns));
        // A view that is scrolled away stays on its rows.
        if self.scrolled > 0 {
            self.scrolled = (self.scrolled + 1).min(self.history.len());
        }
        self.is_all_damaged = true;
    }

    fn at(&self, index: usize) -> Option<&Line> {
        match index.checked_sub(self.history.len()) {
            Some(on_screen) => self.screen.get(on_screen),
            None => self.history.get(index),
        }
    }

    /// The cell that was printed last, which a combining mark joins.
    fn last_cell(&mut self) -> Option<&mut Cell> {
        let mut at = usize::from(self.cursor.column).min(usize::from(self.size.columns));
        let row = &mut self.screen[usize::from(self.cursor.row)];
        while at > 0 {
            at -= 1;
            if row.cells[at].width > 0 {
                return Some(&mut row.cells[at]);
            }
        }
        None
    }

    fn print(&mut self, text: &str) {
        let mut is_joined = false;
        for c in text.chars().filter(|c| !c.is_control()) {
            if (is_combining(c) || is_joined)
                && let Some(cell) = self.last_cell()
                && !cell.text.is_empty()
            {
                // However many marks a program stacks, a cell stays small.
                if cell.text.len() < 32 {
                    cell.text.push(c);
                }
                is_joined = c == '\u{200D}';
                self.damage(self.cursor.row);
                continue;
            }
            let width: u16 = if is_wide(c) { 2 } else { 1 };
            if self.cursor.column + width > self.size.columns {
                self.new_line(true);
            }
            let (row, at) = (
                usize::from(self.cursor.row),
                usize::from(self.cursor.column),
            );
            let cells = &mut self.screen[row].cells;
            // A wide letter written over in one of its halves is gone as a whole.
            if cells[at].width == 0 && at > 0 {
                cells[at - 1] = Cell {
                    style: cells[at - 1].style,
                    ..Cell::default()
                };
            }
            let after = at + usize::from(width);
            if after < cells.len() && cells[after].width == 0 {
                cells[after] = Cell {
                    style: cells[after].style,
                    ..Cell::default()
                };
            }
            cells[at] = Cell {
                text: c.to_string(),
                width: width as u8,
                style: self.style,
            };
            if width == 2 {
                cells[at + 1] = Cell {
                    text: String::new(),
                    width: 0,
                    style: self.style,
                };
            }
            self.cursor.column += width;
            self.damage(self.cursor.row);
        }
    }

    fn set_style(&mut self, words: &str) {
        if words.trim().is_empty() {
            self.style = CellStyle::default();
        }
        for word in words.split_whitespace() {
            let style = &mut self.style;
            match word.split_once('=') {
                Some(("fg", v)) => style.fg = ink(v).unwrap_or_default(),
                Some(("bg", v)) => style.bg = ink(v).unwrap_or_default(),
                Some(("ul", v)) => style.underline_ink = ink(v).unwrap_or_default(),
                Some(("under", v)) => {
                    style.underline = match v {
                        "single" => Underline::Single,
                        "double" => Underline::Double,
                        "curly" => Underline::Curly,
                        "dotted" => Underline::Dotted,
                        "dashed" => Underline::Dashed,
                        _ => Underline::None,
                    }
                }
                _ => match word {
                    "bold" => style.is_bold = true,
                    "italic" => style.is_italic = true,
                    "dim" => style.is_dim = true,
                    "inverse" => style.is_inverse = true,
                    "struck" => style.is_struck = true,
                    "hidden" => style.is_hidden = true,
                    _ => {}
                },
            }
        }
    }

    fn line(&mut self, line: &str, effects: &mut Effects) {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        match word {
            "p" => self.print(rest),
            "n" => self.new_line(false),
            "m" => {
                let mut n = rest
                    .split_whitespace()
                    .map(|w| w.parse::<u16>().unwrap_or(0));
                self.damage(self.cursor.row);
                self.cursor.column = n.next().unwrap_or(0).min(self.size.columns - 1);
                self.cursor.row = n.next().unwrap_or(0).min(self.size.rows - 1);
            }
            "s" => self.set_style(rest),
            "cursor" => {
                self.cursor.is_visible = rest != "hidden";
                self.cursor.shape = match rest {
                    "bar" => CursorShape::Bar,
                    "underline" => CursorShape::Underline,
                    _ => CursorShape::Block,
                };
            }
            "mode" => match rest.split_once(' ') {
                Some(("paste", on)) => self.modes.is_bracketed_paste = on == "on",
                Some(("mouse", on)) => self.modes.is_mouse_reporting = on == "on",
                _ => {}
            },
            "q" => effects.replies.extend_from_slice(b"answer\n"),
            "y" => effects.copy = Some(rest.to_owned()),
            "t" => effects.title = Some(rest.to_owned()),
            "b" => effects.has_bell = true,
            "clear" => {
                self.screen = (0..self.size.rows)
                    .map(|_| blank(self.size.columns))
                    .collect();
                (self.cursor.column, self.cursor.row) = (0, 0);
                self.is_all_damaged = true;
            }
            _ => {}
        }
    }
}

impl Engine for StandIn {
    fn feed(&mut self, bytes: &[u8], source: Source) -> Effects {
        let mut effects = Effects::default();
        let mut unread = std::mem::take(&mut self.unread);
        unread.extend_from_slice(bytes);
        let mut lines = unread.split(|&b| b == b'\n').peekable();
        while let Some(line) = lines.next() {
            if lines.peek().is_none() {
                // Not ended yet. A line that never ends is not kept for ever.
                if line.len() < 1 << 16 {
                    self.unread = line.to_vec();
                }
                break;
            }
            self.line(&String::from_utf8_lossy(line), &mut effects);
        }
        if source == Source::Replay {
            effects = Effects {
                title: effects.title,
                ..Effects::default()
            };
        }
        effects
    }

    fn resize(&mut self, size: Size) {
        let size = size.at_least();
        if size == self.size {
            return;
        }
        // No reflow: rows are cut or filled.
        for row in &mut self.screen {
            row.cells.resize(usize::from(size.columns), Cell::default());
        }
        while self.screen.len() > usize::from(size.rows) {
            if usize::from(self.cursor.row) + 1 >= self.screen.len() && self.cursor.row > 0 {
                let top = self.screen.remove(0);
                self.history.push_back(top);
                self.cursor.row -= 1;
            } else {
                self.screen.pop();
            }
        }
        while self.screen.len() < usize::from(size.rows) {
            self.screen.push(blank(size.columns));
        }
        self.size = size;
        self.scrolled = self.scrolled.min(self.history.len());
        self.cursor.column = self.cursor.column.min(size.columns - 1);
        self.damaged = vec![false; usize::from(size.rows)];
        self.is_all_damaged = true;
    }

    fn size(&self) -> Size {
        self.size
    }

    fn reset(&mut self) {
        let limit = self.limit;
        *self = StandIn::new(self.size);
        self.limit = limit;
    }

    fn read_changes(&mut self, row: &mut Row, changed: &mut dyn FnMut(u16, &Row)) {
        let is_all = std::mem::take(&mut self.is_all_damaged);
        let from = self.history.len() - self.scrolled;
        for at in 0..self.size.rows {
            let on_screen = usize::from(at).checked_sub(self.scrolled);
            if !is_all && !on_screen.is_some_and(|r| self.damaged[r]) {
                continue;
            }
            row.clear();
            let line = self.at(from + usize::from(at));
            for column in 0..usize::from(self.size.columns) {
                match line.and_then(|l| l.cells.get(column)) {
                    Some(c) => row.push(c.text.chars(), c.width, c.style),
                    None => row.push([], 1, CellStyle::default()),
                }
            }
            row.is_wrapped = line.is_some_and(|l| l.is_wrapped);
            changed(at, row);
        }
        self.damaged.fill(false);
    }

    fn damage_all(&mut self) {
        self.is_all_damaged = true;
    }

    fn scroll(&mut self, rows: isize) {
        let to = self.scrolled.saturating_add_signed(rows).min(self.history.len());
        self.is_all_damaged |= to != self.scrolled;
        self.scrolled = to;
    }

    fn scrolled(&self) -> usize {
        self.scrolled
    }

    fn line(&self, index: usize) -> (String, bool) {
        let Some(line) = self.at(index) else { return Default::default() };
        let text: String = line.cells.iter().filter(|c| c.width > 0).map(|c| if c.text.is_empty() { " " } else { c.text.as_str() }).collect();
        (text.trim_end().to_owned(), line.is_wrapped)
    }

    fn history_length(&self) -> usize {
        self.history.len()
    }

    fn set_history_limit(&mut self, rows: usize) {
        self.limit = rows;
        while self.history.len() > rows {
            self.history.pop_front();
            self.is_all_damaged = true;
        }
        self.scrolled = self.scrolled.min(self.history.len());
    }

    fn clear_history(&mut self) {
        self.history.clear();
        self.scrolled = 0;
        self.is_all_damaged = true;
    }

    fn cursor(&self) -> CursorState {
        // At the end of a full row the cursor stands on its last column.
        let row = usize::from(self.cursor.row) + self.scrolled;
        let is_visible = self.cursor.is_visible && row < usize::from(self.size.rows);
        CursorState { column: self.cursor.column.min(self.size.columns - 1), row: row as u16, is_visible, ..self.cursor }
    }

    fn key(&mut self, press: KeyPress) -> Vec<u8> {
        let name = match press.key {
            KeyName::Char(c) => c.to_ascii_lowercase().to_string(),
            other => format!("{other:?}").to_ascii_lowercase(),
        };
        let mods = [(press.mods.ctrl, "ctrl+"), (press.mods.alt, "alt+"), (press.mods.shift, "shift+")];
        let held: String = mods.into_iter().filter_map(|(is_held, word)| is_held.then_some(word)).collect();
        format!("key {held}{name}\n").into_bytes()
    }

    fn paste(&mut self, text: &str) -> Vec<u8> {
        format!("paste {text}\n").into_bytes()
    }

    fn selected_text(&mut self) -> Option<String> {
        self.is_selected.then(|| "selected".to_owned())
    }

    fn mouse(&mut self, event: MouseEvent) -> Vec<u8> {
        let action = match event.action {
            Pointer::Press => "press",
            Pointer::Release => "release",
            Pointer::Motion => return Vec::new(),
        };
        let button = match event.button {
            Some(Button::Left) => "left",
            Some(Button::Right) => "right",
            Some(Button::Middle) => "middle",
            _ => return Vec::new(),
        };
        format!("mouse {action} {button} {} {}\n", event.column, event.row).into_bytes()
    }

    fn select(&mut self, select: Select) {
        self.is_selected = match select {
            Select::All => true,
            Select::Extend { .. } => true,
            Select::Start { .. } | Select::Clear => false,
        };
    }

    fn has_selection(&self) -> bool {
        self.is_selected
    }

    fn modes(&self) -> Modes {
        self.modes
    }
}
