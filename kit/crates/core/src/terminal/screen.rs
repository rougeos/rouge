//! What a drawing keeps of a terminal between frames: one built thing a screen row, built again
//! only when its row changed, the cursor left or came to it, or the look changed. What is built is
//! the backend's ([`Screen::draw`]).

use super::control::Terminal;
use super::engine::{CursorState, Damage, Row, Size};

/// A screen as last drawn.
pub struct Screen<T> {
    rows: Vec<Option<T>>,
    size: Size,
    look: u64,
    cursor: Option<CursorState>,
}

impl<T> Default for Screen<T> {
    fn default() -> Self {
        Screen {
            rows: Vec::new(),
            size: Size {
                columns: 0,
                rows: 0,
            },
            look: 0,
            cursor: None,
        }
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
    pub fn draw(
        &mut self,
        terminal: &Terminal,
        look: u64,
        mut build: impl FnMut(&Row, Option<CursorState>) -> T,
    ) -> Shown<T> {
        terminal.read(|engine| {
            let size = engine.size();
            let cursor = engine.cursor();
            let cursor = cursor.is_visible.then_some(cursor);
            let damage = engine.take_damage();
            if size != self.size || look != self.look || damage == Damage::All {
                (self.size, self.look) = (size, look);
                self.rows.clear();
            }
            self.rows.resize_with(usize::from(size.rows), || None);
            if let Damage::Rows(changed) = damage {
                for row in changed {
                    if let Some(kept) = self.rows.get_mut(usize::from(row)) {
                        *kept = None;
                    }
                }
            }
            if cursor != self.cursor {
                for c in [self.cursor, cursor].into_iter().flatten() {
                    if let Some(kept) = self.rows.get_mut(usize::from(c.row)) {
                        *kept = None;
                    }
                }
                self.cursor = cursor;
            }
            let from = engine.history_length();
            let rows = self
                .rows
                .iter_mut()
                .enumerate()
                .map(|(r, kept)| {
                    kept.get_or_insert_with(|| {
                        build(
                            &engine.row(from + r),
                            cursor.filter(|c| usize::from(c.row) == r),
                        )
                    })
                    .clone()
                })
                .collect();
            Shown { size, rows, cursor }
        })
    }
}
