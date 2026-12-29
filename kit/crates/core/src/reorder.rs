//! Where a dragged row of a template list would go (docs/drags.md, "Rows in another order"; T2060).
//!
//! Pure: from what each record says of itself and where the pointer is in the list's content. Rows are
//! of one height. A row moves with the rows under it that are of its block (a sidebar row's children),
//! and only among the movable blocks of its group (a sidebar's section). Nothing here moves anything:
//! the app is asked to.

/// What one record says of its row.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// The row that moves it: its own key, or that of the row it is a child of.
    pub block: String,
    /// Rows move within their group only. A heading has none.
    pub group: Option<String>,
    /// Its block can be dragged, and another can be dropped before it.
    pub is_movable: bool,
}

/// The place a release would put the dragged block.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// The block it goes before; none for after the last movable one.
    pub before: Option<String>,
    /// Where the place is, in the list's content, from its top: the line is drawn there.
    pub at: f32,
    /// It is where the block already is: a release changes nothing.
    pub is_own: bool,
}

/// A block of one group: its rows are from `start` to `end`, `end` left out.
struct Block<'a> {
    key: &'a str,
    start: usize,
    end: usize,
}

fn blocks<'a>(rows: &'a [Row], group: &str) -> Vec<Block<'a>> {
    let mut out: Vec<Block> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        if row.group.as_deref() != Some(group) {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.key == row.block && last.end == i => last.end = i + 1,
            _ => out.push(Block { key: &row.block, start: i, end: i + 1 }),
        }
    }
    out.retain(|b| rows[b.start].is_movable);
    out
}

/// The rows as they are while `dragged` is held: its own row alone, what is under it closed.
pub fn closed(rows: &[Row], dragged: &str) -> Vec<Row> {
    let mut is_seen = false;
    rows.iter().filter(|r| r.block != dragged || !std::mem::replace(&mut is_seen, true)).cloned().collect()
}

/// The row at `y` points from the top of the content, if it can be dragged: its block's key.
pub fn taken(rows: &[Row], row_height: f32, y: f32) -> Option<&str> {
    if y < 0.0 || row_height <= 0.0 {
        return None;
    }
    let row = rows.get((y / row_height) as usize)?;
    let first = rows.iter().find(|r| r.block == row.block)?;
    (first.is_movable && first.group.is_some()).then_some(first.block.as_str())
}

/// Where `dragged` goes with the pointer at `y`: the nearest place among its group's movable blocks.
/// None when the pointer is more than a row beyond them, or the dragged block is gone or fixed.
pub fn place(rows: &[Row], row_height: f32, dragged: &str, y: f32) -> Option<Place> {
    let group = rows.iter().find(|r| r.block == dragged)?.group.as_deref()?;
    let blocks = blocks(rows, group);
    let own = blocks.iter().position(|b| b.key == dragged)?;
    let top = |row: usize| row as f32 * row_height;
    if y < top(blocks.first()?.start) - row_height || y > top(blocks.last()?.end) + row_height {
        return None;
    }
    // Place `i` is before block `i`; the last one is after the last block.
    let at = |i: usize| blocks.get(i).map_or_else(|| top(blocks[blocks.len() - 1].end), |b| top(b.start));
    let nearest = (0..=blocks.len()).min_by(|&a, &b| (at(a) - y).abs().total_cmp(&(at(b) - y).abs()))?;
    Some(Place {
        before: blocks.get(nearest).map(|b| b.key.to_string()),
        at: at(nearest),
        is_own: nearest == own || nearest == own + 1,
    })
}
