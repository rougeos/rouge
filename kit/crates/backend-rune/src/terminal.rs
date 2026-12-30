//! The terminal element (`kit_core::terminal`) drawn with Rune's cell grid: one element for the
//! whole screen, a row shaped once and kept while it is unchanged.
//!
//! A row is its plain letters as one shaped line. A wide letter, one with combining marks and one
//! that may come from a fallback font is pinned to its own column, so that it cannot move the
//! columns after it. Backgrounds and the selection are fills, the cursor a fill or strokes.
//!
//! A cell is a whole number of device pixels, and the font's size is chosen so that its advance is
//! exactly the cell's width.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};

use kit_core::NodeId;
use kit_core::terminal::engine::{Cell, CursorShape, CursorState, Row, Underline};
use kit_core::terminal::screen::Screen;
use kit_core::terminal::{Size, Terminal, palette};
use rune::{El, GridRow, Span, TextDecoration, TextStyle, Tx, el, grid};

use crate::HANDLE;
use crate::paint::color;
use crate::view::Host;

/// The font's size before it is fitted to whole pixels, in points.
const TEXT: f32 = 13.0;
/// The room around the grid, in points.
const INSET: f32 = 6.0;

/// Goes up with each change, so that what holds a terminal is built again.
static REVISION: AtomicU64 = AtomicU64::new(1);

pub fn revision() -> u64 {
    REVISION.load(Ordering::Relaxed)
}

/// What layout and focus say of one element.
#[derive(Clone, Copy)]
struct Place {
    scale: f32,
    /// The element's own size, in points; zero until it is laid out.
    size: [f32; 2],
    has_keyboard: bool,
}

impl Default for Place {
    fn default() -> Self {
        Place { scale: 1.0, size: [0.0; 2], has_keyboard: false }
    }
}

#[derive(Default)]
struct Drawn {
    /// The one that the screen was drawn from: another one of the same name starts anew.
    terminal: Weak<Terminal>,
    screen: Screen<Rc<GridRow>>,
    place: Arc<Mutex<Place>>,
}

thread_local! {
    static DRAWN: RefCell<HashMap<NodeId, Drawn>> = RefCell::default();
}

/// Elements that are gone take what was drawn for them (host.rs).
pub(crate) fn forget_deleted(gone: &[NodeId]) {
    DRAWN.with_borrow_mut(|all| all.retain(|id, _| !gone.contains(id)));
}

fn rebuild(source: &str) {
    REVISION.fetch_add(1, Ordering::Relaxed);
    let Some(h) = HANDLE.get() else { return };
    let source = source.to_owned();
    h.update_where(move |t| t.nodes.iter().find(|(_, n)| n.props.source.as_deref() == Some(source.as_str())).map(|(id, _)| *id), |_h: &mut Host, _tx: &mut Tx| true);
}

/// A cell's width and height in points, and the style of its text.
#[derive(Clone, Copy)]
struct Metrics {
    width: f32,
    height: f32,
    text: TextStyle,
}

fn metrics(scale: f32) -> Metrics {
    let style = |size: f32| TextStyle::new(size, 400.0).mono();
    let advance = rune::text::measure("0000000000", &[], style(TEXT), None).0 / 10.0;
    let pixels = (advance * scale).round().max(1.0);
    let size = if advance > 0.0 { TEXT * pixels / (advance * scale) } else { TEXT };
    let height = (size * 1.35 * scale).round().max(1.0) / scale;
    Metrics { width: pixels / scale, height, text: style(size) }
}

/// Whether a cell may be part of its row's one line: a single letter that the monospace font has.
fn is_plain(text: &str, cell: &Cell) -> bool {
    let mut letters = text.chars();
    match (letters.next(), letters.next()) {
        (None, _) => true,
        (Some(c), None) => cell.width == 1 && (u32::from(c) < 0x250 || (0x2500..0x25A0).contains(&u32::from(c))),
        _ => false,
    }
}

fn underline_of(range: std::ops::Range<usize>, kind: Underline, ink: rune::Color) -> Option<TextDecoration> {
    let line = TextDecoration::underline(range).color(ink);
    Some(match kind {
        Underline::None => return None,
        Underline::Single => line,
        Underline::Double => line.double(),
        Underline::Curly => line.wavy(),
        Underline::Dotted => line.dotted(),
        Underline::Dashed => line.dashed(),
    })
}

/// What a letter looks like, so that neighbours that look alike are drawn as one run.
#[derive(Clone, Copy, PartialEq)]
struct Look {
    text: rune::Color,
    background: Option<rune::Color>,
    under: Underline,
    under_ink: rune::Color,
    is_bold: bool,
    is_italic: bool,
    is_struck: bool,
}

fn look(cell: &Cell, is_under_block: bool, is_dark: bool) -> Look {
    let paint = palette::paint(&cell.style, is_dark);
    // Under a block cursor the letter is drawn in the background's color.
    let (text, background) = if is_under_block {
        (color(palette::background(is_dark)), Some(color(palette::text(is_dark))))
    } else {
        (color(paint.text), paint.background.map(color))
    };
    Look {
        text,
        background,
        under: cell.style.underline,
        under_ink: color(paint.underline),
        is_bold: cell.style.is_bold,
        is_italic: cell.style.is_italic,
        is_struck: cell.style.is_struck,
    }
}

fn row(row: &Row, cursor: Option<CursorState>, m: Metrics, is_dark: bool, has_keyboard: bool) -> Rc<GridRow> {
    let block = cursor.filter(|c| has_keyboard && c.shape == CursorShape::Block);
    let mut line = String::new();
    // The runs of the line, by bytes, and the backgrounds, by columns.
    let mut runs: Vec<(std::ops::Range<usize>, Look)> = Vec::new();
    let mut fills: Vec<(u16, u16, rune::Color)> = Vec::new();
    let mut pinned: Vec<(u16, u16, &str, Look)> = Vec::new();
    for (column, (text, cell)) in (0u16..).zip(row.cells()) {
        if cell.width == 0 {
            continue;
        }
        let width = u16::from(cell.width);
        let is_under = block.is_some_and(|c| c.column >= column && c.column < column + width);
        let l = look(cell, is_under, is_dark);
        if let Some(background) = l.background {
            match fills.last_mut() {
                Some((_, end, c)) if *end == column && *c == background => *end += width,
                _ => fills.push((column, column + width, background)),
            }
        }
        let start = line.len();
        if is_plain(text, cell) {
            line.push_str(if text.is_empty() { " " } else { text });
            match runs.last_mut() {
                Some((range, last)) if range.end == start && *last == l => range.end = line.len(),
                _ => runs.push((start..line.len(), l)),
            }
        } else {
            (0..width).for_each(|_| line.push(' '));
            pinned.push((column, width, text, l));
        }
    }
    let spans = runs
        .iter()
        .map(|(range, l)| {
            let span = Span::new(range.start, range.end).color(l.text);
            let span = if l.is_bold { span.bold() } else { span };
            if l.is_italic { span.italic() } else { span }
        })
        .collect();
    let mut built = GridRow::new(line, spans, m.text).byte_order(true).wraps(row.is_wrapped);
    for (start, end, c) in fills {
        built = built.fill(start, end, c);
    }
    for (range, l) in &runs {
        if let Some(under) = underline_of(range.clone(), l.under, l.under_ink) {
            built = built.text_decoration(under);
        }
        if l.is_struck {
            built = built.text_decoration(TextDecoration::strikethrough(range.clone()).color(l.text));
        }
    }
    for (column, width, text, l) in pinned {
        let mut style = m.text;
        if l.is_bold {
            style.weight = 700.0;
        }
        style.italic = l.is_italic;
        built = built.cell(column, width, text.to_owned(), style, l.text);
        if let Some(under) = underline_of(0..text.len(), l.under, l.under_ink) {
            built = built.cell_decoration(column, under);
        }
        if l.is_struck {
            built = built.cell_decoration(column, TextDecoration::strikethrough(0..text.len()).color(l.text));
        }
    }
    // The cursor where it is not a filled block: strokes over the text.
    if let Some(c) = cursor.filter(|_| block.is_none()) {
        let (x, w, h) = (f32::from(c.column) * m.width, m.width, m.height);
        let ink = color(palette::text(is_dark));
        let shape = rune::Shape::new();
        built = built.shape(match (has_keyboard, c.shape) {
            (true, CursorShape::Bar) => shape.rect([x, 0.0, 2.0, h], ink),
            (true, _) => shape.rect([x, h - 2.0, w, 2.0], ink),
            // Without the keyboard: an outline, whatever its shape.
            (false, _) => shape.rect([x, 0.0, w, 1.0], ink).rect([x, h - 1.0, w, 1.0], ink).rect([x, 1.0, 1.0, h - 2.0], ink).rect([x + w - 1.0, 1.0, 1.0, h - 2.0], ink),
        });
    }
    Rc::new(built)
}

/// The element of node `id`, showing the terminal that `source` names.
pub fn element(id: NodeId, node_key: &str, source: &str, is_dark: bool) -> El {
    let outer = el().fill(color(palette::background(is_dark))).clip_x().clip_y().focusable(true).cursor(rune::Cursor::Text);
    let terminal = kit_core::terminal::get(source);
    DRAWN.with_borrow_mut(|all| {
        let drawn = all.entry(id).or_default();
        let place = *drawn.place.lock().unwrap();
        let (kept, name) = (drawn.place.clone(), source.to_owned());
        let mut outer = outer.on_focus_change_any(move |on: bool, _tx: &mut Tx| {
            kept.lock().unwrap().has_keyboard = on;
            rebuild(&name);
        });
        let (kept, name) = (drawn.place.clone(), source.to_owned());
        outer = outer.child(el().key(format!("{node_key}-box-{id}-{source}")).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).inert().on_layout_any(move |r: [f32; 4], tx: &mut Tx| {
            let mut place = kept.lock().unwrap();
            let now = Place { scale: tx.scale(), size: [r[2], r[3]], ..*place };
            if now.scale != place.scale || now.size != place.size {
                *place = now;
                drop(place);
                rebuild(&name);
            }
        }));
        let Some(terminal) = terminal else { return outer };
        if !std::ptr::eq(drawn.terminal.as_ptr(), Arc::as_ptr(&terminal)) {
            drawn.terminal = Arc::downgrade(&terminal);
            drawn.screen = Screen::default();
            let name = source.to_owned();
            terminal.set_wake(Arc::new(move || rebuild(&name)));
        }
        let m = metrics(place.scale);
        if place.size != [0.0; 2] {
            let cells = |room: f32, cell: f32| ((room - 2.0 * INSET) / cell).floor().clamp(0.0, 1000.0) as u16;
            terminal.window_holds(Size { columns: cells(place.size[0], m.width), rows: cells(place.size[1], m.height) });
        }
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (is_dark, m.width.to_bits(), m.height.to_bits(), place.scale.to_bits(), place.has_keyboard).hash(&mut hasher);
        let shown = drawn.screen.draw(&terminal, hasher.finish(), |r, cursor| row(r, cursor, m, is_dark, place.has_keyboard));
        let mut cells = grid(shown.size.columns, m.width, m.height, shown.rows).color(color(palette::text(is_dark)));
        if let Some(c) = shown.cursor {
            cells = cells.grid_caret(c.column, c.row);
        }
        // Its corner on a whole pixel.
        let inset = (INSET * place.scale).round() / place.scale;
        outer.child(el().pin(Some(inset), Some(inset), None, None).child(cells))
    })
}
