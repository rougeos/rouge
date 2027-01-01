//! What a drawing keeps of a terminal between frames: one built thing a screen row, built again
//! only when its row changed, the cursor left or came to it, or the look changed. What is built is
//! the backend's ([`Screen::draw`]).

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};

use super::control::Terminal;
use super::engine::{CursorState, Row, Size};

/// A view as last drawn.
pub struct Screen<T> {
    /// The rows as the engine last gave them: what a row is built from again when only the cursor
    /// or the look changed.
    read: Vec<Row>,
    /// A row's mark, a hash of all it holds, once it was asked for: a row that only moved is found
    /// by it without comparing it with every other.
    marks: Vec<Option<u64>>,
    /// Keyed anew for each screen.
    marker: RandomState,
    /// The engine's buffer.
    row: Row,
    built: Vec<Option<T>>,
    /// The rows that changed for this drawing, and what was found built for each. The buffers are
    /// kept from drawing to drawing.
    changed: Vec<(usize, Row)>,
    found: Vec<(Option<u64>, Option<T>)>,
    size: Size,
    look: u64,
    cursor: Option<CursorState>,
}

impl<T> Default for Screen<T> {
    fn default() -> Self {
        Screen {
            read: Vec::new(),
            marks: Vec::new(),
            marker: RandomState::new(),
            row: Row::default(),
            built: Vec::new(),
            changed: Vec::new(),
            found: Vec::new(),
            size: Size { columns: 0, rows: 0 },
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
    ///
    /// One `Screen` is for one terminal: the engine tells each change once, to whoever reads
    /// first.
    pub fn draw(&mut self, terminal: &Terminal, look: u64, mut build: impl FnMut(&Row, Option<CursorState>) -> T) -> Shown<T> {
        let Screen { read, marks, marker, row, built, changed, found, .. } = self;
        // The engine is held only while its changed rows are copied out, not while they are
        // looked for or built.
        let is_first = read.is_empty();
        let mut count = 0;
        let (size, cursor) = terminal.read(|engine| {
            if is_first {
                engine.damage_all();
            }
            let size = engine.size();
            engine.read_changes(row, &mut |at, new| {
                if at >= size.rows {
                    return;
                }
                if count == changed.len() {
                    changed.push((0, Row::default()));
                }
                changed[count].0 = usize::from(at);
                changed[count].1.clone_from(new);
                count += 1;
            });
            let cursor = engine.cursor();
            (size, cursor.is_visible.then_some(cursor))
        });
        let rows = usize::from(size.rows);
        read.resize_with(rows, Row::default);
        marks.resize(rows, None);
        built.resize_with(rows, || None);
        let is_new = size != self.size || look != self.look;
        if is_new {
            (self.size, self.look) = (size, look);
            built.fill_with(|| None);
        }
        // What was built of the row the cursor was drawn on has the cursor in it, and the row it
        // stands on now is to have it: neither takes what another row was built as.
        let drawn_cursor = self.cursor.map(|c| usize::from(c.row));
        let cursor_row = cursor.map(|c| usize::from(c.row));
        // Rows move together, so the last one found says where to look first: one comparison a
        // row, and marks only for what is not there. Never every row against every other.
        let mut shift = 0;
        let mut by_mark: Option<HashMap<u64, usize>> = None;
        found.clear();
        for (at, new) in &changed[..count] {
            let mut mark = None;
            let is_usable = |j: usize, built: &[Option<T>]| built.get(j).is_some_and(Option::is_some) && Some(j) != drawn_cursor;
            let same = (!is_new && Some(*at) != cursor_row)
                .then(|| {
                    at.checked_add_signed(shift).filter(|&j| is_usable(j, built) && read[j] == *new).or_else(|| {
                        let by_mark = by_mark.get_or_insert_with(|| (0..rows).filter(|&j| is_usable(j, built)).map(|j| (*marks[j].get_or_insert_with(|| marker.hash_one(&read[j])), j)).collect());
                        by_mark.get(mark.insert(marker.hash_one(new))).copied().filter(|&j| read[j] == *new)
                    })
                })
                .flatten();
            if let Some(j) = same {
                shift = j as isize - *at as isize;
            }
            found.push(same.map_or((mark, None), |j| (marks[j], built[j].clone())));
        }
        for ((at, new), (mark, kept)) in changed[..count].iter_mut().zip(found.drain(..)) {
            marks[*at] = mark;
            std::mem::swap(&mut read[*at], new);
            built[*at] = kept;
        }
        if cursor != self.cursor {
            for c in [self.cursor, cursor].into_iter().flatten() {
                if let Some(kept) = built.get_mut(usize::from(c.row)) {
                    *kept = None;
                }
            }
            self.cursor = cursor;
        }
        let rows = built
            .iter_mut()
            .zip(read.iter())
            .enumerate()
            .map(|(r, (kept, row))| kept.get_or_insert_with(|| build(row, cursor.filter(|c| usize::from(c.row) == r))).clone())
            .collect();
        Shown { size, rows, cursor }
    }
}
