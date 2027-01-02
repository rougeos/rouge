//! The terminal element (`kit_core::terminal`) drawn with Rune's cell grid: one element for the
//! whole screen, a row shaped once and kept while it is unchanged.
//!
//! A row is its plain letters as one shaped line. Box drawing, blocks and their like are not
//! taken from the font: `terminal_glyphs` draws them to fit the cell. A wide letter, one with
//! combining marks and one that may come from a fallback font is pinned to its own column, so that it cannot move the
//! columns after it. Backgrounds and the selection are fills, the cursor a fill or strokes.
//!
//! A cell is a whole number of device pixels, and the font's size is chosen so that its advance is
//! exactly the cell's width.
//!
//! The keyboard and the pointer come in here and go to the control ([`Terminal`]); what a key
//! does is `kit_core::terminal::keys`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};

use kit_core::NodeId;
use kit_core::protocol::Kind;
use kit_core::terminal::engine::{Button, Cell, CursorShape, CursorState, KeyMods, KeyName, KeyPress, MouseEvent, Pointer, Row, Select, Underline, Unit};
use kit_core::terminal::keys::{self, Action};
use kit_core::terminal::screen::Screen;
use kit_core::terminal::{Size, Terminal, palette};
use rune::{El, GridRow, Ime, ImePurpose, Span, TextDecoration, TextStyle, Tx, el, grid, text};

use crate::HANDLE;
use crate::paint::color;
use crate::terminal_glyphs::{CellPixels, Glyphs, is_ours};
use crate::view::Host;

/// The font's size before it is fitted to whole pixels, in points, where the view says none.
const TEXT: f32 = 13.0;
/// The sizes that a view takes; one outside is held to the nearer end.
const TEXT_SIZES: std::ops::RangeInclusive<f32> = 9.0..=24.0;
/// The room around the grid, in points.
const INSET: f32 = 6.0;

/// Goes up with each change, so that what holds a terminal is built again.
static REVISION: AtomicU64 = AtomicU64::new(1);

pub fn revision() -> u64 {
    REVISION.load(Ordering::Relaxed)
}

/// What layout and focus say of one element.
#[derive(Clone, Default)]
struct Place {
    /// The window's, as the view that last built the element said.
    scale: f32,
    /// The element's own size, in points; zero until it is laid out.
    size: [f32; 2],
    has_keyboard: bool,
    /// What the terminal was last told: that, and the window having the keyboard.
    told: bool,
    /// What a typing method is composing, drawn at the cursor.
    composing: String,
    /// The part of a row that a trackpad has moved and not yet scrolled.
    scrolled: f32,
    /// The button that the program was told is down, and the cell it was last told of.
    held: Option<(Button, u16, u16)>,
    /// The right button's press reached the program, as it went down: its answer may end the way to
    /// it before the button is let go.
    is_handed: bool,
}

#[derive(Default)]
struct Drawn {
    /// The one that the screen was drawn from: another one of the same name starts anew.
    terminal: Weak<Terminal>,
    screen: Screen<Rc<GridRow>>,
    place: Arc<Mutex<Place>>,
    /// The last picture of the terminal, drawn again if it is closed under this element.
    last: Option<Picture>,
}

/// One drawing of a terminal's screen: rows that are built, and nothing of the terminal itself.
struct Picture {
    source: String,
    size: Size,
    rows: Vec<Rc<GridRow>>,
    m: Metrics,
    is_dark: bool,
}

impl Picture {
    fn cells(&self) -> El {
        grid(self.size.columns, self.m.width, self.m.height, self.rows.clone()).color(color(palette::text(self.is_dark)))
    }

    /// `cells` in their place in the element.
    fn placed(&self, cells: El) -> El {
        let inset = inset(self.m.scale);
        el().pin(Some(inset), Some(inset), None, None).child(cells)
    }
}

thread_local! {
    static DRAWN: RefCell<HashMap<NodeId, Drawn>> = RefCell::default();
}

/// Takes the keyboard from what `drawn` last told it to, and forgets what was drawn and done for
/// that terminal: the element shows another one now, or none, or is gone.
fn let_go(drawn: &mut Drawn) {
    let told = {
        let mut place = drawn.place.lock().unwrap();
        (place.composing, place.scrolled, place.held) = (String::new(), 0.0, None);
        std::mem::take(&mut place.told)
    };
    if told && let Some(terminal) = drawn.terminal.upgrade() {
        terminal.focus(false);
    }
    drawn.terminal = Weak::new();
    drawn.screen = Screen::default();
}

/// Elements that are gone take what was drawn for them (host.rs).
pub(crate) fn forget_deleted(gone: &[NodeId]) {
    DRAWN.with_borrow_mut(|all| {
        all.retain(|id, drawn| {
            let is_gone = gone.contains(id);
            if is_gone {
                let_go(drawn);
            }
            !is_gone
        })
    });
}

/// Gives the terminals opened from now on the built engine. Without the feature `terminal-engine`
/// the control runs on its scripted stand-in (docs/terminal.md).
pub fn choose_engine() {
    #[cfg(feature = "terminal-engine")]
    kit_core::terminal::set_engine(kit_terminal_engine::engine);
}

/// The view of the terminal that `source` names was said to be there: its element is built again.
pub fn shown(source: &str) {
    rebuild(source);
}

/// The inset, its corner on a whole pixel.
fn inset(scale: f32) -> f32 {
    (INSET * scale).round() / scale
}

/// The cell under a place in the element, inside a screen of this size.
fn cell_at(x: f32, y: f32, scale: f32, m: Metrics, size: Size) -> (u16, u16) {
    let cell = |at: f32, long: f32, count: u16| (((at - inset(scale)) / long).floor().max(0.0) as u16).min(count.saturating_sub(1));
    (cell(x, m.width, size.columns), cell(y, m.height, size.rows))
}

fn key_mods(m: rune::Mods) -> KeyMods {
    // Off a Mac `cmd` says Control, or the logo key where the person chose it for shortcuts; the
    // two keys stay themselves.
    KeyMods { shift: m.shift, ctrl: m.ctrl, alt: m.alt, meta: m.logo || (cfg!(target_os = "macos") && m.cmd) }
}

/// The person's shortcuts are with Command (D257, D277).
fn is_command_chosen() -> bool {
    cfg!(target_os = "macos") || rune_core::keys::command_is_logo()
}

/// The terminal's key for one of the renderer's; `None` for text of several letters and for keys
/// that no program hears.
fn key_name(k: &rune::KeyEvent) -> Option<KeyName> {
    use rune::Key;
    Some(match &k.key {
        Key::Text(t) => {
            let mut letters = t.chars();
            let c = letters.next()?;
            if letters.next().is_some() {
                return None;
            }
            KeyName::Char(c)
        }
        Key::Command(c) if k.mods.shift => KeyName::Char(c.to_ascii_uppercase()),
        Key::Command(c) => KeyName::Char(*c),
        Key::Up => KeyName::Up,
        Key::Down => KeyName::Down,
        Key::Left => KeyName::Left,
        Key::Right => KeyName::Right,
        Key::Enter => KeyName::Enter,
        Key::Escape => KeyName::Escape,
        Key::Tab => KeyName::Tab,
        Key::Backspace => KeyName::Backspace,
        Key::Delete => KeyName::Delete,
        Key::Insert => KeyName::Insert,
        Key::Home => KeyName::Home,
        Key::End => KeyName::End,
        Key::PageUp => KeyName::PageUp,
        Key::PageDown => KeyName::PageDown,
        Key::Function(n) => KeyName::Function(*n),
        _ => return None,
    })
}

/// The selection to the clipboard. What is not a selection leaves the clipboard as it is.
fn copy(terminal: &Terminal, tx: &mut Tx) {
    if let Some(selected) = terminal.selected_text().filter(|t| !t.is_empty()) {
        tx.copy_then(selected, |_: &mut Host, result, _| {
            if let Err(e) = result {
                eprintln!("kit: what was selected in a terminal was not put on the clipboard: {e}");
            }
        });
    }
}

/// The person asked to paste. The clipboard is read now and for no other reason, off this thread,
/// and nothing of it goes to a session that began meanwhile.
fn paste(terminal: &Arc<Terminal>, tx: &mut Tx) {
    let (to, resets) = (terminal.clone(), terminal.resets());
    tx.read_clipboard(move |_h: &mut Host, content, _tx| {
        if content.has_plain() && to.resets() == resets {
            to.paste(content.text());
        }
    });
}

/// A key while the terminal has the keyboard. False: it is not the terminal's.
fn on_key(terminal: &Arc<Terminal>, k: &rune::KeyEvent, is_repeat: bool, tx: &mut Tx) -> bool {
    let Some(key) = key_name(k) else {
        // Several letters at once, from a keyboard that types them.
        let rune::Key::Text(typed) = &k.key else { return false };
        terminal.text(typed);
        return true;
    };
    let press = KeyPress { key, mods: key_mods(k.mods), is_repeat };
    match keys::action(press, terminal.has_selection(), is_command_chosen()) {
        Action::Pass => return false,
        Action::Send => terminal.key(press),
        Action::Copy { then_clear } => {
            if !is_repeat {
                copy(terminal, tx);
                if then_clear {
                    terminal.select(Select::Clear);
                }
            }
        }
        Action::Paste => {
            if !is_repeat {
                paste(terminal, tx);
            }
        }
        Action::Page(pages) => terminal.scroll(pages * isize::try_from(terminal.size().rows.saturating_sub(1).max(1)).unwrap_or(1)),
        Action::End { is_oldest } => terminal.scroll(if is_oldest { isize::MAX / 2 } else { isize::MIN / 2 }),
    }
    true
}

/// An action that the app asks for, as its menus do (`TerminalHandle`), of the terminal `of` that
/// `source` names now.
pub fn act(source: &str, of: &Arc<Terminal>, action: &str) {
    let Some(h) = HANDLE.get() else { return };
    let (source, action) = (source.to_owned(), action.to_owned());
    let (of, resets) = (Arc::downgrade(of), of.resets());
    let name = source.clone();
    h.update_where(move |t| t.nodes.iter().find(|(_, n)| n.props.source.as_deref() == Some(name.as_str())).map(|(id, _)| *id), move |_h: &mut Host, tx: &mut Tx| {
        let Some(terminal) = kit_core::terminal::get(&source) else { return false };
        if std::ptr::eq(of.as_ptr(), Arc::as_ptr(&terminal)) {
            asked(&terminal, resets, &action, tx);
        }
        true
    });
}

/// An action that was asked for after `resets` resets: of a session that has ended since, nothing
/// is done.
fn asked(terminal: &Arc<Terminal>, resets: u64, action: &str, tx: &mut Tx) {
    if terminal.resets() != resets {
        return;
    }
    match action {
        "copy" => copy(terminal, tx),
        "paste" => paste(terminal, tx),
        "selectAll" => terminal.select(Select::All),
        "clearHistory" => terminal.clear_history(),
        _ => {}
    }
}

/// The terminal element that has the keyboard.
fn with_keyboard(h: &Host, tx: &Tx) -> Option<(NodeId, Arc<Terminal>)> {
    let tree = h.tree();
    let id = tree.find_key_in(h.root, tx.focused()?)?;
    let node = &tree.nodes[&id];
    if node.kind != Kind::Terminal {
        return None;
    }
    Some((id, kit_core::terminal::get(node.props.source.as_deref()?)?))
}

/// What a typing method makes. False: no terminal has the keyboard.
pub(crate) fn composed(h: &mut Host, ime: &Ime, tx: &mut Tx) -> bool {
    let Some((id, terminal)) = with_keyboard(h, tx) else { return false };
    let composing = match ime {
        Ime::Preedit(text, ..) => text.clone(),
        Ime::Commit(text) => {
            // A letter alone is its key, so that the program's keyboard modes hold for it.
            let mut letters = text.chars();
            match (letters.next(), letters.next()) {
                (Some(c), None) if !c.is_control() => terminal.key(KeyPress { key: KeyName::Char(c), mods: KeyMods::default(), is_repeat: false }),
                _ => terminal.text(text),
            }
            String::new()
        }
        Ime::Select(_) | Ime::Enabled | Ime::Disabled => return false,
    };
    let source = h.tree().nodes[&id].props.source.clone().unwrap_or_default();
    DRAWN.with_borrow(|all| {
        if let Some(drawn) = all.get(&id) {
            drawn.place.lock().unwrap().composing = composing;
        }
    });
    rebuild(&source);
    tx.live_only();
    true
}

fn rebuild(source: &str) {
    REVISION.fetch_add(1, Ordering::Relaxed);
    let Some(h) = HANDLE.get() else { return };
    let source = source.to_owned();
    h.update_where(move |t| t.nodes.iter().find(|(_, n)| n.props.source.as_deref() == Some(source.as_str())).map(|(id, _)| *id), |_h: &mut Host, _tx: &mut Tx| true);
}

/// A cell's width and height in points, and the style of its text.
#[derive(Clone, Copy)]
pub(crate) struct Metrics {
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) text: TextStyle,
    pub(crate) scale: f32,
}

/// The size that a view asks for.
fn text_size(asked: Option<f32>) -> f32 {
    asked.filter(|s| s.is_finite()).map_or(TEXT, |s| s.clamp(*TEXT_SIZES.start(), *TEXT_SIZES.end()))
}

/// The cell's width and height in points and the font's size, for a font whose letter at `asked`
/// points is `advance` wide: the width is the nearest whole number of device pixels, the font's
/// size is the one with exactly that advance, and the height follows that size.
fn fit(asked: f32, advance: f32, scale: f32) -> (f32, f32, f32) {
    let pixels = (advance * scale).round().max(1.0);
    let size = if advance > 0.0 { asked * pixels / (advance * scale) } else { asked };
    (pixels / scale, (size * 1.35 * scale).round().max(1.0) / scale, size)
}

pub(crate) fn metrics(scale: f32, asked: Option<f32>) -> Metrics {
    let style = |size: f32| TextStyle::new(size, 400.0).mono();
    let asked = text_size(asked);
    let advance = rune::text::measure("0000000000", &[], style(asked), None).0 / 10.0;
    let (width, height, size) = fit(asked, advance, scale);
    Metrics { width, height, text: style(size), scale }
}

/// Whether a cell may be part of its row's one line: a single letter that the monospace font has.
fn is_plain(text: &str, cell: &Cell) -> bool {
    let mut letters = text.chars();
    match (letters.next(), letters.next()) {
        (None, _) => true,
        (Some(c), None) => cell.width == 1 && u32::from(c) < 0x250,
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

pub(crate) fn row(row: &Row, cursor: Option<CursorState>, m: Metrics, is_dark: bool, has_keyboard: bool) -> Rc<GridRow> {
    let block = cursor.filter(|c| has_keyboard && c.shape == CursorShape::Block);
    let mut line = String::new();
    // The runs of the line, by bytes, and the backgrounds, by columns.
    let mut runs: Vec<(std::ops::Range<usize>, Look)> = Vec::new();
    let mut fills: Vec<(u16, u16, rune::Color)> = Vec::new();
    let mut pinned: Vec<(u16, u16, &str, Look)> = Vec::new();
    // The characters that are drawn, and the line as a screen reader reads it with them.
    let pixels = CellPixels::new(m.width, m.height, m.text.size, m.scale);
    let mut glyphs = Glyphs::default();
    let mut read = String::new();
    let mut has_glyphs = false;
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
        let mut letters = text.chars();
        let drawn = match (letters.next(), letters.next()) {
            (Some(c), None) if cell.width == 1 && is_ours(c) => Some(c),
            _ => None,
        };
        if drawn.is_some() || is_plain(text, cell) {
            // A drawn character leaves a space in the line, so that its underline is drawn and the
            // letters after it stay where they are.
            let shown = if drawn.is_some() || text.is_empty() { " " } else { text };
            line.push_str(shown);
            read.push_str(if drawn.is_some() { text } else { shown });
            if let Some(c) = drawn {
                glyphs.push(c, column, pixels, l.text);
                has_glyphs = true;
            }
            match runs.last_mut() {
                Some((range, last)) if range.end == start && *last == l => range.end = line.len(),
                _ => runs.push((start..line.len(), l)),
            }
        } else {
            (0..width).for_each(|_| {
                line.push(' ');
                read.push(' ');
            });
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
    let row_selected = row.selected;
    let mut built = GridRow::new(line, spans, m.text).byte_order(true).wraps(row.is_wrapped);
    for (start, end, c) in fills {
        built = built.fill(start, end, c);
    }
    // Over the cells' own backgrounds, under the letters.
    if let Some((first, last)) = row_selected {
        built = built.fill(first, last.saturating_add(1), color(palette::selection(is_dark)));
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
    if has_glyphs {
        built = built.reading_line(read);
    }
    let mut shape = glyphs.shape(m.scale);
    // The cursor where it is not a filled block: strokes over the text.
    if let Some(c) = cursor.filter(|_| block.is_none()) {
        let (x, w, h) = (f32::from(c.column) * m.width, m.width, m.height);
        let ink = color(palette::text(is_dark));
        shape = match (has_keyboard, c.shape) {
            (true, CursorShape::Bar) => shape.rect([x, 0.0, 2.0, h], ink),
            (true, _) => shape.rect([x, h - 2.0, w, 2.0], ink),
            // Without the keyboard: an outline, whatever its shape.
            (false, _) => shape.rect([x, 0.0, w, 1.0], ink).rect([x, h - 1.0, w, 1.0], ink).rect([x, 1.0, 1.0, h - 2.0], ink).rect([x + w - 1.0, 1.0, 1.0, h - 2.0], ink),
        };
    }
    if !shape.is_empty() {
        built = built.shape(shape);
    }
    Rc::new(built)
}

/// A window got the keyboard or lost it: its terminals are drawn again, and told.
pub(crate) fn window_changed() {
    REVISION.fetch_add(1, Ordering::Relaxed);
}

/// The window of `h` was left: its terminals lose the keyboard now, not at its next frame.
pub(crate) fn window_left(h: &Host) {
    let tree = h.tree();
    DRAWN.with_borrow(|all| {
        for (id, drawn) in all {
            if !tree.nodes.get(id).is_some_and(|n| tree.find_key_in(h.root, &n.key) == Some(*id)) {
                continue;
            }
            let told = std::mem::take(&mut drawn.place.lock().unwrap().told);
            if told && let Some(terminal) = drawn.terminal.upgrade() {
                terminal.focus(false);
            }
        }
    });
}

/// The element of node `id`, showing the terminal that `source` names, in a window of `scale`
/// pixels a point that has the keyboard or not.
pub fn element(id: NodeId, node_key: &str, source: &str, asked_size: Option<f32>, is_dark: bool, scale: f32, in_front: bool) -> El {
    let outer = el().fill(color(palette::background(is_dark))).clip_x().clip_y().focusable(true).autofocus().cursor(rune::Cursor::Text);
    let terminal = kit_core::terminal::get(source);
    DRAWN.with_borrow_mut(|all| {
        let drawn = all.entry(id).or_default();
        let is_another = !terminal.as_ref().is_some_and(|t| std::ptr::eq(drawn.terminal.as_ptr(), Arc::as_ptr(t)));
        if is_another {
            let_go(drawn);
        }
        // Before anything is fitted to it: a new element's first frame is drawn before its layout.
        let place = {
            let mut place = drawn.place.lock().unwrap();
            place.scale = scale;
            place.clone()
        };
        let (kept, name, shown) = (drawn.place.clone(), source.to_owned(), terminal.as_ref().map(Arc::downgrade));
        let mut outer = outer.on_focus_change_any(move |on: bool, _tx: &mut Tx| {
            let is_left = {
                let mut place = kept.lock().unwrap();
                place.has_keyboard = on;
                // That it went is told at once; that it came, by the frame that knows the window.
                !on && std::mem::take(&mut place.told)
            };
            if is_left && let Some(terminal) = shown.as_ref().and_then(Weak::upgrade) {
                terminal.focus(false);
            }
            rebuild(&name);
        });
        let (kept, name) = (drawn.place.clone(), source.to_owned());
        outer = outer.child(el().key(format!("{node_key}-box-{id}-{source}")).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).inert().on_layout_any(move |r: [f32; 4], tx: &mut Tx| {
            let mut place = kept.lock().unwrap();
            if tx.scale() != place.scale || [r[2], r[3]] != place.size {
                (place.scale, place.size) = (tx.scale(), [r[2], r[3]]);
                drop(place);
                rebuild(&name);
            }
        }));
        let Some(terminal) = terminal else {
            // A terminal that was closed under its element, as a tab goes: what it drew last, until
            // the element goes too. No keys, no pointer and no caret.
            drawn.last.take_if(|l| l.source != source);
            let Some(last) = &drawn.last else { return outer };
            return outer.fill(color(palette::background(last.is_dark))).child(last.placed(last.cells()));
        };
        if is_another {
            drawn.terminal = Arc::downgrade(&terminal);
            let name = source.to_owned();
            terminal.set_wake(Arc::new(move || rebuild(&name)));
        }
        let has_the_keyboard = place.has_keyboard && in_front;
        if has_the_keyboard != place.told {
            drawn.place.lock().unwrap().told = has_the_keyboard;
            terminal.focus(has_the_keyboard);
        }
        let m = metrics(place.scale, asked_size);
        if place.size != [0.0; 2] {
            let cells = |room: f32, cell: f32| ((room - 2.0 * INSET) / cell).floor().clamp(0.0, 1000.0) as u16;
            terminal.window_holds(Size { columns: cells(place.size[0], m.width), rows: cells(place.size[1], m.height) });
        }
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (is_dark, m.width.to_bits(), m.height.to_bits(), m.text.size.to_bits(), place.scale.to_bits(), place.has_keyboard).hash(&mut hasher);
        let shown = drawn.screen.draw(&terminal, hasher.finish(), |r, cursor| row(r, cursor, m, is_dark, place.has_keyboard));
        outer = input(outer, &terminal, &drawn.place, source, m, shown.size);
        let picture = drawn.last.insert(Picture { source: source.to_owned(), size: shown.size, rows: shown.rows, m, is_dark });
        let mut cells = picture.cells();
        if let Some(c) = shown.cursor {
            cells = cells.grid_caret(c.column, c.row);
        }
        let inset = inset(place.scale);
        outer = outer.child(picture.placed(cells));
        // The typing method's list opens at the cursor, and what it composes is shown there.
        if place.has_keyboard {
            let at = shown.cursor.unwrap_or_default();
            let (x, y) = (inset + f32::from(at.column) * m.width, inset + f32::from(at.row) * m.height);
            outer = outer.child(el().absolute(x, y).w(m.width).h(m.height).ime_cursor().ime_purpose(ImePurpose::Terminal));
            if !place.composing.is_empty() {
                let shown = text(place.composing.clone()).font(m.text).color(color(palette::text(is_dark)));
                outer = outer.child(el().absolute(x, y).h(m.height).inert().fill(color(palette::selection(is_dark))).child(shown));
            }
        }
        outer
    })
}

/// The element's keys, pointer and wheel, for one terminal as it is drawn now.
fn input(outer: El, terminal: &Arc<Terminal>, place: &Arc<Mutex<Place>>, source: &str, m: Metrics, size: Size) -> El {
    let t = terminal.clone();
    let outer = outer.on_key_any(move |k: &rune::KeyEvent, tx: &mut Tx| {
        let is_taken = on_key(&t, k, tx.key_repeat(), tx);
        if is_taken {
            tx.live_only();
        }
        is_taken
    });
    let (t, kept, name) = (terminal.clone(), place.clone(), source.to_owned());
    let outer = outer.pointer_buttons([rune::PointerButton::Secondary, rune::PointerButton::Middle]).on_drag_any(move |d: &mut rune::Drag, tx: &mut Tx| {
        tx.live_only();
        let button = match tx.button() {
            rune::PointerButton::Secondary => Button::Right,
            rune::PointerButton::Middle => Button::Middle,
            _ => Button::Left,
        };
        let mods = tx.mods();
        let scale = kept.lock().unwrap().scale;
        let (column, row) = cell_at(d.x, d.y, scale, m, size);
        let event = |action| MouseEvent { action, button: Some(button), column, row, mods: key_mods(mods) };
        let held = kept.lock().unwrap().held;
        match d.phase {
            rune::Phase::Down => {
                // The press that brings a window forward is not the program's (D213).
                if crate::signals::is_activating(tx) && !crate::shell::active() {
                    return;
                }
                crate::signals::forget_secondary();
                let is_heard = t.hears_input();
                if t.mouse(event(Pointer::Press)) {
                    let mut place = kept.lock().unwrap();
                    (place.held, place.is_handed) = (Some((button, column, row)), is_heard);
                } else if button == Button::Left {
                    if mods.cmd && t.open_link(column, row) {
                        return;
                    }
                    let unit = match d.clicks {
                        2 => Unit::Word,
                        3.. => Unit::Line,
                        _ => Unit::Cell,
                    };
                    if mods.shift && t.has_selection() {
                        t.select(Select::Extend { column, row });
                    } else {
                        t.select(Select::Start { column, row, unit });
                    }
                }
            }
            rune::Phase::Move => match held {
                Some((button, at, on)) => {
                    if (at, on) != (column, row) {
                        kept.lock().unwrap().held = Some((button, column, row));
                        t.mouse(event(Pointer::Motion));
                    }
                }
                None if button == Button::Left => {
                    // Past an edge the view moves a row, so that the selection goes on into it.
                    if d.y < 0.0 {
                        t.scroll(1);
                    } else if d.y > d.h {
                        t.scroll(-1);
                    }
                    t.select(Select::Extend { column, row });
                }
                None => {}
            },
            rune::Phase::Up => {
                // The press went to the program: no menu around the terminal is its too (T2989).
                if let Some((Button::Right, ..)) = held
                    && kept.lock().unwrap().is_handed
                {
                    crate::signals::take_secondary(d.window);
                }
                if held.is_some() {
                    kept.lock().unwrap().held = None;
                    t.mouse(event(Pointer::Release));
                }
            }
        }
        rebuild(&name);
    });
    let (t, kept) = (terminal.clone(), place.clone());
    let outer = outer.on_pointer_move_any(move |p: rune::PointerEvent, tx: &mut Tx| {
        tx.live_only();
        if !p.pressing {
            let scale = kept.lock().unwrap().scale;
            let (column, row) = cell_at(p.x, p.y, scale, m, size);
            // The engine says nothing unless the program asked to hear every movement.
            t.mouse(MouseEvent { action: Pointer::Motion, button: None, column, row, mods: key_mods(tx.mods()) });
        }
    });
    let (t, kept, name) = (terminal.clone(), place.clone(), source.to_owned());
    outer.on_wheel_any(move |w: rune::WheelEvent, tx: &mut Tx| {
        tx.live_only();
        let (rows, scale) = {
            let mut place = kept.lock().unwrap();
            place.scrolled += w.dy / m.height;
            let rows = place.scrolled.trunc();
            place.scrolled -= rows;
            (rows as isize, place.scale)
        };
        let (column, row) = cell_at(w.x, w.y, scale, m, size);
        if rows != 0 {
            t.wheel(rows, column, row, key_mods(w.mods));
            rebuild(&name);
        }
        true
    })
}

/// The arithmetic of a cell at the sizes a view may ask for.
#[cfg(test)]
mod cells {
    use super::*;

    #[test]
    fn a_size_is_13_unless_said_and_is_held_to_its_range() {
        assert_eq!(text_size(None), 13.0);
        assert_eq!(text_size(Some(f32::NAN)), 13.0);
        assert_eq!(text_size(Some(11.5)), 11.5);
        assert_eq!((text_size(Some(1.0)), text_size(Some(100.0))), (9.0, 24.0));
    }

    /// For a font whose letter is 0.6 of its size wide.
    #[test]
    fn a_cell_is_whole_device_pixels_and_follows_the_size() {
        let cell = |size: f32, scale: f32| {
            let (width, height, fitted) = fit(size, size * 0.6, scale);
            for long in [width, height] {
                assert!((long * scale - (long * scale).round()).abs() < 1e-3, "{size} at {scale}: {long}");
            }
            // The font's letter is exactly as wide as the cell.
            assert!((fitted * 0.6 - width).abs() < 1e-3);
            ((width * scale).round() as u32, (height * scale).round() as u32)
        };
        assert_eq!(cell(13.0, 2.0), (16, 36));
        assert_eq!(cell(12.0, 2.0).0, 14);
        assert_eq!(cell(11.0, 2.0), (13, 29));
        assert_eq!(cell(12.0, 1.0), (7, 16));
        // Two sizes may come to one cell, and then to one size of font.
        assert_eq!(cell(11.0, 1.0), cell(12.0, 1.0));
        for scale in [1.0, 1.5, 2.0] {
            (18..=48).for_each(|half| _ = cell(half as f32 / 2.0, scale));
        }
    }
}

/// The view over the built engine, in a window that is never shown: what keys, typed text and the
/// pointer send, what is copied, and what a key costs up to the frame's drawing list.
#[cfg(all(test, feature = "terminal-engine"))]
mod tests {
    use std::sync::mpsc::{Receiver, channel};
    use std::time::{Duration, Instant};

    use kit_core::terminal::{Call, News, Took};
    use rune::{Key, KeyEvent, Mods};

    use super::*;

    const SCALE: f32 = 1.0;

    struct Window {
        rt: rune::Runtime<Host>,
        terminal: Arc<Terminal>,
        heard: Receiver<News>,
        /// The last frame's time: each frame is later than the one before, as on a screen.
        at: f64,
    }

    impl Window {
        fn open(source: &str) -> Window {
            Window::at_scale(source, SCALE)
        }

        /// `open` in a window of `scale` pixels a point.
        fn at_scale(source: &str, scale: f32) -> Window {
            choose_engine();
            let (send, heard) = channel();
            let send = Mutex::new(send);
            let terminal = kit_core::terminal::open(source, Arc::new(move |_, n| _ = send.lock().unwrap().send(n)));
            terminal.go_live();
            let host = Host::default();
            let batch = format!(r#"{{"ops":[["c",1,"view",{{"tw":{{"w":640,"h":400}}}}],["c",2,"terminal",{{"source":"{source}","tw":{{"w":640,"h":400}}}}],["a",1,2,0],["a",0,1,0]]}}"#);
            host.program.apply(kit_core::protocol::decode_batch(&batch).unwrap().ops);
            let spec = rune::AppSpec::<Host>::new("terminal", (640.0, 400.0), Host::default, crate::view::view);
            let mut rt = rune::App::new(spec).presence_opt_in(true).on_ime(composed).headless_runtime((640.0, 400.0), rune::Env::new(false, scale));
            rt.update(move |s, _tx| *s = host);
            rt.frame(0.0);
            // A window that was never given the keyboard takes every press for the one that
            // brings it forward, which is nobody's (D213).
            rt.window_focus(true);
            rt.update(|h, tx| {
                let key = h.tree().nodes[&2].key.clone();
                tx.focus(key, false)
            });
            let mut w = Window { rt, terminal, heard, at: 0.0 };
            w.draw();
            w.draw();
            w
        }

        /// A frame with everything the terminal has, as a wake-up of the window brings one.
        fn draw(&mut self) {
            self.rt.update(|_, _| {});
            self.at += 0.016;
            self.rt.frame(self.at);
        }

        fn key(&mut self, key: Key, mods: Mods) {
            self.rt.key(KeyEvent { key, mods });
            self.draw();
        }

        /// The bytes of the next call to the program, answered as written.
        fn sent(&mut self) -> Vec<u8> {
            loop {
                let Ok(news) = self.heard.recv_timeout(Duration::from_secs(10)) else {
                    let shown = self.terminal.screen_text();
                    panic!("no call; focus {}, screen {:?}", self.rt.has_focus(), &shown[shown.len().saturating_sub(80)..]);
                };
                if let News::Call { ticket, call } = news {
                    self.terminal.answered(ticket, Took::Written);
                    if let Call::Input(bytes) = call {
                        return bytes;
                    }
                }
            }
        }

        fn shows(&mut self, output: &str, last: &str) {
            self.terminal.write(output.as_bytes().to_vec());
            let began = Instant::now();
            while !self.terminal.screen_text().ends_with(last) {
                assert!(began.elapsed() < Duration::from_secs(10), "{:?}", self.terminal.screen_text());
                std::thread::yield_now();
            }
            self.draw();
        }

        /// Nothing was sent. What else is asked of the program meanwhile is answered, so that the
        /// next call is not held behind it.
        fn quiet(&self) {
            std::thread::sleep(Duration::from_millis(50));
            while let Ok(news) = self.heard.try_recv() {
                if let News::Call { ticket, call } = news {
                    assert!(!matches!(call, Call::Input(_)), "sent {call:?}");
                    self.terminal.answered(ticket, Took::Written);
                }
            }
        }
    }

    /// The sizes that the program is told until it is told nothing more for a while.
    fn sizes(w: &Window) -> Vec<Size> {
        let mut sizes = Vec::new();
        while let Ok(news) = w.heard.recv_timeout(Duration::from_millis(300)) {
            if let News::Call { ticket, call } = news {
                w.terminal.answered(ticket, Took::Written);
                if let Call::Resize(size) = call {
                    sizes.push(size);
                }
            }
        }
        sizes
    }

    #[test]
    fn another_text_size_tells_one_new_size_and_keeps_the_text_and_the_selection() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("sizes");
            let grid = |m: Metrics| Size { columns: ((640.0 - 2.0 * INSET) / m.width).floor() as u16, rows: ((400.0 - 2.0 * INSET) / m.height).floor() as u16 };
            assert_eq!(sizes(&w), [grid(metrics(SCALE, None))]);
            w.shows("kept text", "kept text");
            w.terminal.select(Select::All);
            let selected = w.terminal.selected_text();
            let large = grid(metrics(SCALE, Some(20.0)));
            assert_ne!(large, grid(metrics(SCALE, None)));
            patch(&mut w, r#"["u",2,{"text_size":20}]"#);
            assert_eq!(sizes(&w), [large]);
            assert_eq!(w.terminal.size(), large);
            assert!(w.terminal.screen_text().ends_with("kept text"));
            assert_eq!(w.terminal.selected_text(), selected);
            patch(&mut w, r#"["u",2,{"text_size":null}]"#);
            assert_eq!(sizes(&w), [grid(metrics(SCALE, None))]);
        });
    }

    #[test]
    fn the_pointer_finds_the_cell_of_the_text_size() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("sized-pointer");
            w.shows("\x1b[?1000h\x1b[?1006hready", "ready");
            patch(&mut w, r#"["u",2,{"text_size":20}]"#);
            sizes(&w);
            let m = metrics(SCALE, Some(20.0));
            let (x, y) = (inset(SCALE) + 30.5 * m.width, inset(SCALE) + 10.5 * m.height);
            assert_ne!(cell_at(x, y, SCALE, metrics(SCALE, None), w.terminal.size()), (30, 10));
            w.rt.pointer_move(x, y);
            w.draw();
            w.rt.pointer_down(x, y);
            w.draw();
            assert_eq!(w.sent(), b"\x1b[<0;31;11M");
            w.rt.pointer_up(x, y);
            w.draw();
        });
    }

    fn held(ctrl: bool) -> Mods {
        // Off a Mac `cmd` is Control too.
        Mods { ctrl, cmd: ctrl && !cfg!(target_os = "macos"), ..Mods::default() }
    }

    /// What the program's output copies, heard up to its bell, which comes after. No frame is
    /// drawn meanwhile.
    fn copies(terminal: &Terminal, heard: &Receiver<News>) -> Vec<String> {
        // The bell rings once in a quarter of a second.
        std::thread::sleep(Duration::from_millis(300));
        terminal.write(b"\x1b]52;c;aGVsbG8=\x07\x07".to_vec());
        let mut copies = Vec::new();
        loop {
            match heard.recv_timeout(Duration::from_secs(10)).unwrap() {
                News::Copy(text) => copies.push(text),
                News::Bell => return copies,
                News::Call { ticket, .. } => terminal.answered(ticket, Took::Written),
                _ => {}
            }
        }
    }

    fn other(source: &str) -> (Arc<Terminal>, Receiver<News>) {
        let (send, heard) = channel();
        let send = Mutex::new(send);
        let terminal = kit_core::terminal::open(source, Arc::new(move |_, n| _ = send.lock().unwrap().send(n)));
        terminal.go_live();
        (terminal, heard)
    }

    fn patch(w: &mut Window, ops: &str) {
        let batch = format!(r#"{{"ops":[{ops}]}}"#);
        w.rt.update(move |h, _tx| h.program.apply(kit_core::protocol::decode_batch(&batch).unwrap().ops));
        w.draw();
        w.draw();
    }

    /// A context menu around the terminal, as an element that listens for one: a secondary press
    /// that went to the program is not told to it, and every other way to ask for the menu is.
    #[test]
    fn a_press_that_the_program_got_opens_no_menu_around_the_terminal() {
        rune::credentials::scoped_headless(|| {
            let (menus, asked) = channel();
            let menus = Mutex::new(menus);
            *crate::SINK.lock().unwrap() = Some(Arc::new(move |e| {
                if let kit_core::protocol::Event::Context { id: 1, .. } = e {
                    _ = menus.lock().unwrap().send(());
                }
            }));
            let mut w = Window::open("menus");
            patch(&mut w, r#"["u",1,{"ev":2048}]"#);
            let press = |w: &mut Window| {
                w.rt.secondary_down(40.0, 20.0);
                w.draw();
                w.rt.secondary_up(40.0, 20.0);
                w.draw();
                asked.try_iter().count()
            };
            let around = |w: &mut Window| w.rt.state.tree().nodes[&1].key.clone();
            assert_eq!(press(&mut w), 1, "the program asked for nothing");
            w.quiet();
            w.shows("\x1b[?1000h\x1b[?1006hasking", "asking");
            assert_eq!(press(&mut w), 0, "the program got the press");
            let sent = String::from_utf8(w.sent()).unwrap();
            assert!(sent.starts_with("\x1b[<2;") && sent.ends_with('M'), "{sent:?}");
            let released = String::from_utf8(w.sent()).unwrap();
            assert!(released.starts_with("\x1b[<2;") && released.ends_with('m'), "{released:?}");
            let shift = Mods { shift: true, ..Mods::default() };
            w.rt.physical_observation(rune::PhysicalInput::Modifiers(shift));
            assert_eq!(press(&mut w), 1, "Shift keeps the press the person's");
            w.quiet();
            w.rt.physical_observation(rune::PhysicalInput::Modifiers(Mods::default()));
            w.key(Key::ContextMenu, Mods::default());
            assert_eq!(asked.try_iter().count(), 1, "the menu key");
            let key = around(&mut w);
            assert!(w.rt.accessibility_action(&key, rune::a11y::Action::ShowContextMenu, None));
            w.draw();
            assert_eq!(asked.try_iter().count(), 1, "assistive technology");
            // A finger held still: the runtime times no hold on an element that drags.
            w.at += 1.0;
            w.rt.touch(1, rune::TouchPhase::Started, 40.0, 20.0, w.at);
            w.draw();
            w.at += 2.0;
            w.draw();
            w.rt.touch(1, rune::TouchPhase::Ended, 40.0, 20.0, w.at);
            w.draw();
            assert_eq!(asked.try_iter().count(), 0, "press and hold");
            // The answer to a press ends the way to the program before the button is let go: the press
            // was the program's all the same. The next one is the person's.
            w.rt.secondary_down(40.0, 20.0);
            w.draw();
            loop {
                let news = w.heard.recv_timeout(Duration::from_secs(10)).expect("a call");
                if let News::Call { ticket, call: Call::Input(_) } = news {
                    w.terminal.answered(ticket, Took::Over);
                    break;
                }
            }
            w.rt.secondary_up(40.0, 20.0);
            w.draw();
            assert_eq!(asked.try_iter().count(), 0, "the program got this press");
            assert_eq!(press(&mut w), 1, "nothing reaches the program any more");
            *crate::SINK.lock().unwrap() = None;
        });
    }

    #[test]
    fn a_terminal_that_is_replaced_never_keeps_the_keyboard() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("first");
            let (second, heard) = other("second");
            assert_eq!(copies(&w.terminal, &w.heard), ["hello"]);
            patch(&mut w, r#"["u",2,{"source":"second"}]"#);
            assert_eq!(copies(&w.terminal, &w.heard), Vec::<String>::new());
            assert_eq!(copies(&second, &heard), ["hello"]);
            patch(&mut w, r#"["u",2,{"source":"none of that name"}]"#);
            assert_eq!(copies(&second, &heard), Vec::<String>::new());
        });
    }

    #[test]
    fn a_hidden_terminal_does_not_keep_the_keyboard() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("hidden");
            assert_eq!(copies(&w.terminal, &w.heard), ["hello"]);
            patch(&mut w, r#"["u",1,{"tw":{"w":640,"h":400,"hidden":true}}]"#);
            assert_eq!(copies(&w.terminal, &w.heard), Vec::<String>::new());
        });
    }

    #[test]
    fn a_window_that_stops_being_the_active_one_takes_the_keyboard_at_once() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("inactive");
            assert_eq!(copies(&w.terminal, &w.heard), ["hello"]);
            // The display server's word, and no frame after it.
            w.rt.update(|h, tx| crate::activation::activated(h, false, tx));
            assert_eq!(copies(&w.terminal, &w.heard), Vec::<String>::new());
        });
    }

    #[test]
    fn a_terminal_that_another_element_takes_the_keyboard_from_hears_it() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("leaves");
            let (second, heard) = other("takes");
            patch(&mut w, r#"["c",3,"terminal",{"source":"takes","tw":{"w":640,"h":400}}],["a",1,3,0]"#);
            assert_eq!(copies(&w.terminal, &w.heard), ["hello"]);
            w.rt.update(|h, tx| {
                let key = h.tree().nodes[&3].key.clone();
                tx.focus(key, false)
            });
            w.draw();
            assert_eq!(copies(&w.terminal, &w.heard), Vec::<String>::new());
            w.draw();
            assert_eq!(copies(&second, &heard), ["hello"]);
        });
    }

    /// A tab chosen makes the other terminal's element anew, and that one's first frame comes
    /// before its layout (T3157). The size asked is one that the machine's monospace font is fitted to
    /// otherwise at 1 than at the scale.
    #[test]
    fn a_new_element_s_first_frame_is_fitted_to_the_window_s_scale() {
        rune::credentials::scoped_headless(|| {
            for (scale, before, after) in [(2.0, "tab at 2", "next tab at 2"), (16.0 / 9.0, "tab shrunk", "next tab shrunk")] {
                let mut w = Window::at_scale(before, scale);
                kit_core::terminal::open(after, Arc::new(|_, _| {})).go_live();
                let differs = |asked: &f32| metrics(scale, Some(*asked)).text.size != metrics(1.0, Some(*asked)).text.size;
                let asked = (18..=48).map(|half| half as f32 / 2.0).find(differs).expect("a size that tells the scales apart");
                let batch = format!(r#"{{"ops":[["d",1,2],["c",3,"terminal",{{"source":"{after}","text_size":{asked},"tw":{{"w":640,"h":400}}}}],["a",1,3,0]]}}"#);
                w.rt.update(move |h, _tx| h.program.apply(kit_core::protocol::decode_batch(&batch).unwrap().ops));
                // One frame, and no other: what `draw` gives.
                w.draw();
                let drawn = DRAWN.with_borrow(|all| all[&3].last.as_ref().unwrap().m);
                let own = metrics(scale, Some(asked));
                assert_eq!((drawn.text.size, drawn.width, drawn.scale), (own.text.size, own.width, scale));
            }
        });
    }

    /// Whether a screen reader finds `text` in the window.
    fn reads(w: &Window, text: &str) -> bool {
        w.rt.accessibility_tree().nodes.iter().any(|(_, n)| n.value().or_else(|| n.label()).is_some_and(|v| v.contains(text)))
    }

    /// A tab that closes: the terminal is closed a moment before its element is removed, and a
    /// frame may come between the two (T3043).
    #[test]
    fn a_closed_terminal_keeps_its_text_until_its_element_goes() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("closing");
            w.shows("kept text", "kept text");
            assert!(reads(&w, "kept text"));
            w.quiet();
            kit_core::terminal::close("closing", &w.terminal);
            // Anything that builds the element again.
            let rebuilt = |w: &mut Window| {
                window_changed();
                w.draw();
            };
            rebuilt(&mut w);
            assert!(reads(&w, "kept text"), "the first frame after the close");
            rebuilt(&mut w);
            assert!(reads(&w, "kept text"), "and the one after");
            w.key(Key::Text("a".into()), Mods::default());
            w.quiet();
            let m = metrics(SCALE, None);
            let y = inset(SCALE) + m.height / 2.0;
            w.rt.pointer_down(inset(SCALE) + 1.0, y);
            w.draw();
            w.rt.pointer_move(inset(SCALE) + 4.0 * m.width, y);
            w.draw();
            w.rt.pointer_up(inset(SCALE) + 4.0 * m.width, y);
            w.draw();
            assert!(!w.terminal.has_selection());
            // Another source that never was there shows nothing, and the text does not come back.
            patch(&mut w, r#"["u",2,{"source":"never there"}]"#);
            assert!(!reads(&w, "kept text"));
            patch(&mut w, r#"["u",2,{"source":"closing"}]"#);
            assert!(!reads(&w, "kept text"));
            // The batch as the app's own is applied, which lets the tables by node go.
            let batch = kit_core::protocol::decode_batch(r#"{"ops":[["d",1,2]]}"#).unwrap();
            w.rt.update(move |h, tx| _ = h.apply_batch(batch, &Rc::new(crate::host::Landing { input: None, batch: 0 }), tx));
            w.draw();
            DRAWN.with_borrow(|all| assert!(!all.contains_key(&2)));
        });
    }

    #[test]
    fn a_new_terminal_of_the_same_name_replaces_a_closed_one_at_once() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("again");
            w.shows("old text", "old text");
            kit_core::terminal::close("again", &w.terminal);
            window_changed();
            w.draw();
            let (second, _heard) = other("again");
            window_changed();
            w.draw();
            assert!(!reads(&w, "old text"));
            second.write(b"new text".to_vec());
            let began = Instant::now();
            while !second.screen_text().ends_with("new text") {
                assert!(began.elapsed() < Duration::from_secs(10), "{:?}", second.screen_text());
                std::thread::yield_now();
            }
            window_changed();
            w.draw();
            assert!(reads(&w, "new text"));
        });
    }

    #[test]
    fn shift_insert_pastes() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("inserts");
            let clipboard = rune::clipboard::memory();
            w.rt.use_clipboard(&clipboard);
            w.shows("hello", "hello");
            w.terminal.select(Select::All);
            w.key(Key::Command('c'), held(true));
            w.quiet();
            w.key(Key::Insert, Mods { shift: true, ..Mods::default() });
            w.draw();
            assert_eq!(w.sent(), b"hello");
        });
    }

    #[test]
    fn several_lines_from_the_keyboard_wait_for_the_apps_word() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("lines");
            let clipboard = rune::clipboard::memory();
            w.rt.use_clipboard(&clipboard);
            w.shows("one\r\ntwo", "two");
            w.terminal.select(Select::All);
            w.key(Key::Command('c'), held(true));
            w.quiet();
            w.key(Key::Insert, Mods { shift: true, ..Mods::default() });
            w.draw();
            let ticket = loop {
                match w.heard.recv_timeout(Duration::from_secs(10)).expect("a question") {
                    News::ConfirmPaste { ticket, lines } => {
                        assert_eq!(lines, 2);
                        break ticket;
                    }
                    News::Call { ticket, call } => {
                        assert!(!matches!(call, Call::Input(_)), "sent {call:?}");
                        w.terminal.answered(ticket, Took::Written);
                    }
                    _ => {}
                }
            };
            w.quiet();
            w.terminal.answer_paste(ticket, true);
            assert_eq!(w.sent(), b"one\rtwo");
        });
    }

    #[test]
    fn what_a_menu_asked_before_a_reset_is_not_done_after_it() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("menu");
            let before = w.terminal.resets();
            w.terminal.reset();
            w.terminal.go_live();
            w.shows("the new session", "session");
            let terminal = w.terminal.clone();
            w.rt.update(move |_h, tx| asked(&terminal, before, "selectAll", tx));
            assert!(!w.terminal.has_selection());
        });
    }

    #[test]
    fn keys_and_typed_text_reach_the_program() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("keys");
            w.key(Key::Text("a".into()), Mods::default());
            assert_eq!(w.sent(), b"a");
            w.key(Key::Enter, Mods::default());
            assert_eq!(w.sent(), b"\r");
            w.key(Key::Up, Mods::default());
            assert_eq!(w.sent(), b"\x1b[A");
            w.key(Key::Tab, Mods::default());
            assert_eq!(w.sent(), b"\t");
            w.key(Key::Command('c'), held(true));
            assert_eq!(w.sent(), [3]);
            w.key(Key::Command('d'), held(true));
            assert_eq!(w.sent(), [4]);
            w.rt.ime(Ime::Commit("né 世".into()));
            w.draw();
            assert_eq!(w.sent(), "né 世".as_bytes());
        });
    }

    #[test]
    fn a_drag_selects_and_control_c_copies_and_then_interrupts() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("selects");
            w.shows("hello world", "hello world");
            let m = metrics(SCALE, None);
            let at = |column: f32| (inset(SCALE) + column * m.width + 1.0, inset(SCALE) + m.height / 2.0);
            let ((x0, y0), (x1, y1)) = (at(0.0), at(4.0));
            w.rt.pointer_move(x0, y0);
            w.draw();
            w.rt.pointer_down(x0, y0);
            w.draw();
            w.rt.pointer_move(x1, y1);
            w.draw();
            w.rt.pointer_up(x1, y1);
            w.draw();
            assert_eq!(w.terminal.selected_text().as_deref(), Some("hello"));
            let clipboard = rune::clipboard::memory();
            w.rt.use_clipboard(&clipboard);
            w.key(Key::Command('c'), held(true));
            w.quiet();
            assert_eq!(clipboard.text().as_deref().map(String::as_str), Some("hello"));
            assert!(!w.terminal.has_selection());
            w.key(Key::Command('c'), held(true));
            assert_eq!(w.sent(), [3]);
            w.key(Key::Command('v'), held(true));
            w.draw();
            assert_eq!(w.sent(), b"hello");
        });
    }

    #[test]
    fn a_program_that_asked_for_the_mouse_gets_it_and_the_wheel() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("mouse");
            w.shows("\x1b[?1000h\x1b[?1006hready", "ready");
            let m = metrics(SCALE, None);
            let (x, y) = (inset(SCALE) + 2.5 * m.width, inset(SCALE) + 1.5 * m.height);
            // The press that brings the window forward is not the program's.
            w.rt.window_focus(false);
            w.rt.pointer_down(x, y);
            w.draw();
            w.rt.pointer_up(x, y);
            w.draw();
            w.quiet();
            w.rt.window_focus(true);
            w.draw();
            w.rt.pointer_move(x, y);
            w.draw();
            w.rt.pointer_down(x, y);
            w.draw();
            assert_eq!(w.sent(), b"\x1b[<0;3;2M");
            w.rt.pointer_up(x, y);
            w.draw();
            assert_eq!(w.sent(), b"\x1b[<0;3;2m");
            assert!(!w.terminal.has_selection());
        });
    }

    /// Not a check: prints what a key costs from the press, through the program's echo, to the next
    /// frame's drawing list, on a full screen of colored text. The drawing by the graphics card is
    /// not in it.
    #[test]
    fn a_program_copies_only_while_its_window_has_the_keyboard() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("copies");
            // What is heard until the program's bell, which is rung after its copy.
            let copied = |w: &mut Window| {
                w.terminal.write(b"\x1b]52;c;aGVsbG8=\x07\x07".to_vec());
                let mut copies = Vec::new();
                loop {
                    match w.heard.recv_timeout(Duration::from_secs(10)).unwrap() {
                        News::Copy(text) => copies.push(text),
                        News::Bell => break,
                        News::Call { ticket, call } => {
                            assert!(!matches!(call, Call::Input(_)), "a copy sent {call:?}");
                            w.terminal.answered(ticket, Took::Written);
                        }
                        _ => {}
                    }
                }
                w.draw();
                // The bell rings once in a quarter of a second.
                std::thread::sleep(Duration::from_millis(300));
                copies
            };
            assert_eq!(copied(&mut w), ["hello"]);
            w.rt.window_focus(false);
            w.draw();
            assert_eq!(copied(&mut w), Vec::<String>::new());
            w.rt.window_focus(true);
            w.draw();
            assert_eq!(copied(&mut w), ["hello"]);
        });
    }

    #[test]
    fn figures_for_a_key_to_its_frame() {
        rune::credentials::scoped_headless(|| {
            let mut w = Window::open("figures");
            let line: String = (0..100).map(|n| format!("\x1b[3{}mw{n} ", n % 8)).collect();
            w.shows(&format!("{}\r\n$ ", line.repeat(30)), "$");
            let mut times: Vec<[Duration; 2]> = (0..200)
                .map(|_| {
                    let began = Instant::now();
                    w.rt.key(KeyEvent { key: Key::Text("x".into()), mods: Mods::default() });
                    w.draw();
                    let echo = w.sent();
                    let sent = began.elapsed();
                    let before = w.terminal.screen_text();
                    w.terminal.write(echo);
                    while w.terminal.screen_text() == before {
                        assert!(began.elapsed() < Duration::from_secs(10), "no echo on the screen");
                        // Asked without a rest, the check holds the lock that the echo is read under.
                        std::thread::sleep(Duration::from_micros(50));
                    }
                    w.draw();
                    [sent, began.elapsed()]
                })
                .collect();
            for (i, what) in [(0, "key to the program's bytes"), (1, "key to the frame with its echo")] {
                times.sort_by_key(|t| t[i]);
                println!("FIGURE {what}: median {:?}, 95th {:?}, most {:?} ({} rows of {} columns)", times[100][i], times[190][i], times[199][i], w.terminal.size().rows, w.terminal.size().columns);
            }
        });
    }
}
