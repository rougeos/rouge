//! The terminal control's engine: libghostty-vt behind [`kit_core::terminal::engine::Engine`].
//! Nothing outside this crate names the library.
#![cfg(feature = "linked")]

mod ffi;

use std::ptr::NonNull;

use kit_core::terminal::engine::{
    Button, CellStyle, CursorShape, CursorState, Effects, Engine, Ink, KeyName, KeyPress, Modes, MouseEvent, Pointer, Row, Select, Size, Source, Underline, Unit,
};

/// Lines of history a terminal keeps until it is told another number.
pub const HISTORY: usize = 10_000;
/// The most columns and rows the engine is ever given.
const MOST: u16 = 1000;
/// The most that a selection hands over at once.
const SELECTED_MOST: usize = 16 << 20;
/// The longest address of a link.
const LINK_MOST: usize = 2048;

/// A new engine of this size.
pub fn engine(size: Size) -> Box<dyn Engine> {
    Box::new(Vt::new(size, HISTORY))
}

struct Vt {
    raw: NonNull<ffi::Kvt>,
    size: Size,
    history: usize,
    /// The changed row being read, a cell a column.
    cells: Vec<ffi::Cell>,
    letters: Vec<char>,
}

// SAFETY: the handle is used through `&mut self` or `&self` of one owner, and the control calls it
// under its own lock. The library has no thread-local state for a terminal.
unsafe impl Send for Vt {}

impl Drop for Vt {
    fn drop(&mut self) {
        // SAFETY: made by kvt_new, freed once.
        unsafe { ffi::kvt_free(self.raw.as_ptr()) }
    }
}

fn open(size: Size, history: usize) -> NonNull<ffi::Kvt> {
    // SAFETY: plain values in.
    let raw = unsafe { ffi::kvt_new(size.columns, size.rows, history) };
    NonNull::new(raw).expect("memory for a terminal")
}

fn bounded(size: Size) -> Size {
    let size = size.at_least();
    Size { columns: size.columns.min(MOST), rows: size.rows.min(MOST) }
}

/// The bytes that `take` points at, copied.
///
/// # Safety
/// `at` is null or points at `len` bytes that stay until the next feed.
unsafe fn copied(at: *const u8, len: usize) -> Option<Vec<u8>> {
    (!at.is_null()).then(|| if len == 0 { Vec::new() } else { unsafe { std::slice::from_raw_parts(at, len) }.to_vec() })
}

fn ink(packed: u32) -> Ink {
    let [kind, r, g, b] = packed.to_be_bytes();
    match kind {
        1 => Ink::Indexed(b),
        2 => Ink::Rgb(r, g, b),
        _ => Ink::Default,
    }
}

fn style(cell: &ffi::Cell) -> CellStyle {
    let is = |bit: u16| cell.flags & (1 << bit) != 0;
    CellStyle {
        fg: ink(cell.fg),
        bg: ink(cell.bg),
        underline_ink: ink(cell.underline_ink),
        underline: match cell.flags >> 8 & 7 {
            1 => Underline::Single,
            2 => Underline::Double,
            3 => Underline::Curly,
            4 => Underline::Dotted,
            5 => Underline::Dashed,
            _ => Underline::None,
        },
        is_bold: is(0),
        is_italic: is(1),
        is_dim: is(2),
        is_inverse: is(3),
        is_hidden: is(4),
        is_struck: is(5),
    }
}

/// A cell's letters: what is no letter, or would act as a control, is left out.
fn letters(cell: &ffi::Cell) -> impl Iterator<Item = char> + '_ {
    let count = usize::from(cell.count).min(cell.letters.len());
    cell.letters[..count].iter().filter_map(|&c| char::from_u32(c)).filter(|c| !c.is_control())
}

fn fill(row: &mut Row, cells: &[ffi::Cell], scratch: &mut Vec<char>) {
    for cell in cells {
        scratch.clear();
        if cell.width > 0 {
            scratch.extend(letters(cell));
        }
        row.push(scratch.iter().copied(), cell.width.min(2), style(cell));
    }
}

/// Asks twice: how much room, then the bytes.
fn text_of(mut ask: impl FnMut(*mut u8, usize) -> usize, most: usize) -> Option<String> {
    let need = ask(std::ptr::null_mut(), 0);
    if need == 0 || need > most {
        return None;
    }
    let mut out = vec![0; need];
    let got = ask(out.as_mut_ptr(), out.len());
    out.truncate(got.min(need));
    Some(String::from_utf8_lossy(&out).into_owned())
}

fn modifiers(m: kit_core::terminal::engine::KeyMods) -> u32 {
    u32::from(m.shift) | u32::from(m.ctrl) << 1 | u32::from(m.alt) << 2 | u32::from(m.meta) << 3
}

impl Vt {
    fn new(size: Size, history: usize) -> Vt {
        let size = bounded(size);
        Vt { raw: open(size, history), size, history, cells: vec![ffi::Cell::default(); usize::from(size.columns)], letters: Vec::new() }
    }

    fn raw(&self) -> *mut ffi::Kvt {
        self.raw.as_ptr()
    }

    fn mode(&self, which: i32) -> bool {
        // SAFETY: a live handle.
        unsafe { ffi::kvt_mode(self.raw(), which) != 0 }
    }
}

impl Engine for Vt {
    fn feed(&mut self, bytes: &[u8], source: Source) -> Effects {
        let raw = self.raw();
        let mut len = 0;
        // SAFETY: a live handle, and a slice with its own length. Each text is copied before the
        // next call that could move it.
        let (replies, copy, title, has_bell) = unsafe {
            ffi::kvt_feed(raw, bytes.as_ptr(), bytes.len(), i32::from(source == Source::Live));
            let at = ffi::kvt_replies(raw, &mut len);
            let replies = copied(at, len);
            let at = ffi::kvt_copy(raw, &mut len);
            let copy = copied(at, len);
            let at = ffi::kvt_title(raw, &mut len);
            let title = copied(at, len);
            (replies, copy, title, ffi::kvt_bell(raw) != 0)
        };
        let title = title.map(|t| String::from_utf8_lossy(&t).into_owned());
        if source == Source::Replay {
            return Effects { title, ..Effects::default() };
        }
        Effects {
            replies: replies.unwrap_or_default(),
            // A copy that is no text is not put on the clipboard.
            copy: copy.and_then(|c| String::from_utf8(c).ok()),
            title,
            has_bell,
        }
    }

    fn resize(&mut self, size: Size) {
        let size = bounded(size);
        if size == self.size {
            return;
        }
        // SAFETY: a live handle.
        if unsafe { ffi::kvt_resize(self.raw(), size.columns, size.rows) } == 0 {
            return;
        }
        self.size = size;
        self.cells.resize(usize::from(size.columns), ffi::Cell::default());
    }

    fn size(&self) -> Size {
        self.size
    }

    fn reset(&mut self) {
        // A new one: nothing of the program before stays, a mode or a half sequence included.
        let fresh = open(self.size, self.history);
        // SAFETY: the old handle is freed once and not used again.
        unsafe { ffi::kvt_free(std::mem::replace(&mut self.raw, fresh).as_ptr()) }
    }

    fn read_changes(&mut self, row: &mut Row, changed: &mut dyn FnMut(u16, &Row)) {
        let raw = self.raw();
        let columns = self.size.columns;
        // SAFETY: `cells` has `columns` cells, which is what kvt_next is told.
        unsafe {
            if ffi::kvt_begin(raw) == 0 {
                return;
            }
            let (mut at, mut is_wrapped, mut selected) = (0, 0, [1u16, 0]);
            while ffi::kvt_next(raw, &mut at, self.cells.as_mut_ptr(), columns, &mut is_wrapped, &mut selected) != 0 {
                if at >= self.size.rows {
                    break;
                }
                row.clear();
                fill(row, &self.cells, &mut self.letters);
                row.is_wrapped = is_wrapped != 0;
                row.selected = (selected[0] <= selected[1]).then(|| (selected[0].min(columns - 1), selected[1].min(columns - 1)));
                changed(at, row);
            }
            ffi::kvt_end(raw);
        }
    }

    fn damage_all(&mut self) {
        // SAFETY: a live handle.
        unsafe { ffi::kvt_damage_all(self.raw()) }
    }

    fn scroll(&mut self, rows: isize) {
        // SAFETY: a live handle.
        unsafe { ffi::kvt_scroll(self.raw(), rows) }
    }

    fn scrolled(&self) -> usize {
        // SAFETY: a live handle.
        unsafe { ffi::kvt_scrolled(self.raw()) }
    }

    fn line(&self, index: usize) -> (String, bool) {
        let mut cells = vec![ffi::Cell::default(); usize::from(self.size.columns)];
        let mut is_wrapped = 0;
        // SAFETY: `cells` has as many cells as is said.
        let has = unsafe { ffi::kvt_line(self.raw(), index, cells.as_mut_ptr(), self.size.columns, &mut is_wrapped) };
        if has == 0 {
            return (String::new(), false);
        }
        let mut row = Row::default();
        fill(&mut row, &cells, &mut Vec::new());
        (row.line(), is_wrapped != 0)
    }

    fn history_length(&self) -> usize {
        // SAFETY: a live handle.
        unsafe { ffi::kvt_history(self.raw()) }
    }

    fn set_history_limit(&mut self, rows: usize) {
        self.history = rows;
        // SAFETY: a live handle.
        unsafe { ffi::kvt_history_limit(self.raw(), rows) }
    }

    fn clear_history(&mut self) {
        // SAFETY: a live handle.
        unsafe { ffi::kvt_clear_history(self.raw()) }
    }

    fn cursor(&self) -> CursorState {
        // SAFETY: a live handle.
        let c = unsafe { ffi::kvt_cursor(self.raw()) };
        CursorState {
            column: c.column.min(self.size.columns - 1),
            row: c.row.min(self.size.rows - 1),
            shape: match c.shape {
                0 => CursorShape::Bar,
                2 => CursorShape::Underline,
                _ => CursorShape::Block,
            },
            is_visible: c.is_visible != 0,
        }
    }

    fn modes(&self) -> Modes {
        Modes {
            is_bracketed_paste: self.mode(ffi::BRACKETED),
            is_alternate_screen: self.mode(ffi::ALTERNATE),
            is_application_cursor: self.mode(ffi::APP_CURSOR),
            is_application_keypad: self.mode(ffi::APP_KEYPAD),
            is_focus_reporting: self.mode(ffi::FOCUS),
            is_mouse_reporting: self.mode(ffi::MOUSE),
            is_alternate_scroll: self.mode(ffi::ALT_SCROLL),
        }
    }

    fn key(&mut self, press: KeyPress) -> Vec<u8> {
        let (key, letter) = match press.key {
            KeyName::Char(c) => (0, Some(c)),
            KeyName::Enter => (1, None),
            KeyName::Tab => (2, None),
            KeyName::Backspace => (3, None),
            KeyName::Escape => (4, None),
            KeyName::Delete => (5, None),
            KeyName::Insert => (6, None),
            KeyName::Home => (7, None),
            KeyName::End => (8, None),
            KeyName::PageUp => (9, None),
            KeyName::PageDown => (10, None),
            KeyName::Up => (11, None),
            KeyName::Down => (12, None),
            KeyName::Left => (13, None),
            KeyName::Right => (14, None),
            KeyName::Function(n) => (100 + i32::from(n.clamp(1, 24)) - 1, None),
        };
        let mut buffer = [0; 4];
        let text = letter.filter(|c| !c.is_control()).map_or("", |c| c.encode_utf8(&mut buffer));
        let unshifted = letter.map_or(0, |c| u32::from(c.to_ascii_lowercase()));
        let mut out = [0; 128];
        // SAFETY: each pointer comes with its length.
        let n = unsafe { ffi::kvt_key(self.raw(), key, unshifted, text.as_ptr(), text.len(), modifiers(press.mods), press.is_repeat.into(), out.as_mut_ptr(), out.len()) };
        out[..n.min(out.len())].to_vec()
    }

    fn paste(&mut self, text: &str) -> Vec<u8> {
        if text.is_empty() {
            return Vec::new();
        }
        let raw = self.raw();
        // The library keeps some control characters. The second half of the table (U+0080 to
        // U+009F) has another way to say the start of a mark's end, so none of it passes. Where
        // nothing marks the paste, each of the others is a key that a shell or an editor acts on.
        let is_marked = self.mode(ffi::BRACKETED);
        let text = if is_marked { text.to_owned() } else { text.replace("\r\n", "\n") };
        let clean: String = text
            .chars()
            .map(|c| if c.is_control() && (c >= '\u{80}' || !is_marked && !matches!(c, '\t' | '\n' | '\r')) { ' ' } else { c })
            .collect();
        // Changed in place by the encoder, the same way each time.
        let mut data = clean.into_bytes();
        // SAFETY: each pointer comes with its length.
        unsafe {
            let need = ffi::kvt_paste(raw, data.as_mut_ptr(), data.len(), std::ptr::null_mut(), 0);
            let mut out = vec![0; need];
            let n = ffi::kvt_paste(raw, data.as_mut_ptr(), data.len(), out.as_mut_ptr(), out.len());
            out.truncate(n.min(need));
            out
        }
    }

    fn mouse(&mut self, event: MouseEvent) -> Vec<u8> {
        let action = match event.action {
            Pointer::Press => 0,
            Pointer::Release => 1,
            Pointer::Motion => 2,
        };
        let button = event.button.map_or(0, |b| match b {
            Button::Left => 1,
            Button::Right => 2,
            Button::Middle => 3,
            Button::WheelUp => 4,
            Button::WheelDown => 5,
            Button::WheelLeft => 6,
            Button::WheelRight => 7,
        });
        let is_held = matches!(event.button, Some(Button::Left | Button::Right | Button::Middle)) && event.action != Pointer::Release;
        let column = event.column.min(self.size.columns - 1);
        let row = event.row.min(self.size.rows - 1);
        let mut out = [0; 64];
        // SAFETY: the buffer comes with its length.
        let n = unsafe { ffi::kvt_mouse(self.raw(), action, button, column, row, modifiers(event.mods), is_held.into(), out.as_mut_ptr(), out.len()) };
        out[..n.min(out.len())].to_vec()
    }

    fn focus(&mut self, has_keyboard: bool) -> Vec<u8> {
        let mut out = [0; 16];
        // SAFETY: the buffer comes with its length.
        let n = unsafe { ffi::kvt_focus(self.raw(), has_keyboard.into(), out.as_mut_ptr(), out.len()) };
        out[..n.min(out.len())].to_vec()
    }

    fn select(&mut self, select: Select) {
        let raw = self.raw();
        let (columns, rows) = (self.size.columns - 1, self.size.rows - 1);
        // SAFETY: a live handle; the cell is inside the view.
        unsafe {
            match select {
                Select::Start { column, row, unit } => ffi::kvt_select_start(raw, column.min(columns), row.min(rows), match unit {
                    Unit::Cell => 0,
                    Unit::Word => 1,
                    Unit::Line => 2,
                }),
                Select::Extend { column, row } => ffi::kvt_select_extend(raw, column.min(columns), row.min(rows)),
                Select::All => ffi::kvt_select_all(raw),
                Select::Clear => ffi::kvt_select_clear(raw),
            }
        }
    }

    fn has_selection(&self) -> bool {
        // SAFETY: a live handle.
        unsafe { ffi::kvt_has_selection(self.raw()) != 0 }
    }

    fn selected_text(&mut self) -> Option<String> {
        let raw = self.raw();
        // SAFETY: the buffer comes with its length.
        text_of(|at, cap| unsafe { ffi::kvt_selected_text(raw, at, cap) }, SELECTED_MOST)
    }

    fn link_at(&mut self, column: u16, row: u16) -> Option<String> {
        if column >= self.size.columns || row >= self.size.rows {
            return None;
        }
        let mut out = vec![0; LINK_MOST];
        // SAFETY: the buffer comes with its length.
        let n = unsafe { ffi::kvt_link(self.raw(), column, row, out.as_mut_ptr(), out.len()) };
        if n == 0 || n > out.len() {
            return None;
        }
        out.truncate(n);
        String::from_utf8(out).ok().filter(|a| !a.chars().any(char::is_control))
    }
}
