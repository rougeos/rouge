//! What a drawing keeps of a terminal between frames: one built thing a screen row, built again
//! only when its row changed, the cursor left or came to it, or the look changed. What is built is
//! the backend's ([`Screen::draw`]).

use super::control::Terminal;
use super::engine::{CursorState, Row, Size};

/// A view as last drawn.
pub struct Screen<T> {
    /// The rows as the engine last gave them: what a row is built from again when only the cursor
    /// or the look changed.
    read: Vec<Row>,
    /// The engine's buffer.
    row: Row,
    built: Vec<Option<T>>,
    /// `read` and `built` as they were before this drawing, where a row that only moved is found.
    before: (Vec<Row>, Vec<Option<T>>),
    size: Size,
    look: u64,
    cursor: Option<CursorState>,
}

impl<T> Default for Screen<T> {
    fn default() -> Self {
        Screen { read: Vec::new(), row: Row::default(), built: Vec::new(), before: (Vec::new(), Vec::new()), size: Size { columns: 0, rows: 0 }, look: 0, cursor: None }
    }
}

/// What a drawing is made of.
pub struct Shown<T> {
    pub size: Size,
    pub rows: Vec<T>,
    /// The cursor, where the program shows it.
    pub cursor: Option<CursorState>,
}

impl<T: Clone> Screen<T> {
    /// `look` names everything that rows are drawn with besides their cells (light or dark, the
    /// cell's size, whether the keyboard is here): another one builds every row again. `build`
    /// gets a row and, if the cursor stands on it, the cursor.
    ///
    /// One `Screen` is for one terminal: the engine tells each change once, to whoever reads
    /// first.
    pub fn draw(&mut self, terminal: &Terminal, look: u64, mut build: impl FnMut(&Row, Option<CursorState>) -> T) -> Shown<T> {
        let Screen { read, row, built, before, .. } = self;
        before.0.clone_from(read);
        before.1.clone_from(built);
        // Not the row the cursor was drawn on: what was built of it has the cursor in it.
        let drawn_cursor = self.cursor.map(|c| usize::from(c.row));
        // The engine is held only while its changed rows are copied out, not while they are built.
        let is_first = read.is_empty();
        let (size, cursor) = terminal.read(|engine| {
            if is_first {
                engine.damage_all();
            }
            let size = engine.size();
            read.resize_with(usize::from(size.rows), Row::default);
            built.resize_with(usize::from(size.rows), || None);
            engine.read_changes(row, &mut |at, changed| {
                let at = usize::from(at);
                if let Some(kept) = read.get_mut(at) {
                    kept.clone_from(changed);
                    let (rows, made) = &*before;
                    built[at] = (0..rows.len()).find(|&j| Some(j) != drawn_cursor && rows[j] == *changed).and_then(|j| made.get(j).cloned().flatten());
                }
            });
            let cursor = engine.cursor();
            (size, cursor.is_visible.then_some(cursor))
        });
        if size != self.size || look != self.look {
            (self.size, self.look) = (size, look);
            self.built.fill_with(|| None);
        }
        if cursor != self.cursor {
            for c in [self.cursor, cursor].into_iter().flatten() {
                if let Some(kept) = self.built.get_mut(usize::from(c.row)) {
                    *kept = None;
                }
            }
            self.cursor = cursor;
        }
        let rows = self
            .built
            .iter_mut()
            .zip(&self.read)
            .enumerate()
            .map(|(r, (kept, row))| kept.get_or_insert_with(|| build(row, cursor.filter(|c| usize::from(c.row) == r))).clone())
            .collect();
        Shown { size, rows, cursor }
    }
}
