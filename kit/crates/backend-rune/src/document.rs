//! A text field whose text is a document (kit_core's `document`; T791): the string the app gives and
//! hears, as the text and the lines' kinds that the field's editor holds, and what editing it does
//! beyond an ordinary field.

use kit_core::document::{self, Document, Line};
use kit_core::style::TextStyle;
use kit_core::{NodeId, theme};
use rune::{Block, ClipboardContent, Mark, RichStyle, TaskStyle, TextEdit};

use crate::host::Host;
use crate::paint;

/// The title's size, and its weight.
const TITLE: (f32, f32) = (24.0, 600.0);

fn block(line: Line) -> Block {
    match line {
        Line::Text => Block::Paragraph,
        Line::Bullet(level) => Block::Bullet(level),
        Line::Number(level) => Block::Numbered(level),
        Line::NumberFrom { level, number } => Block::NumberedFrom { level, number },
        Line::Task { level, done } => Block::Task { level, done },
    }
}

fn lines(edit: &TextEdit) -> Vec<Line> {
    let line = |block: &Block| match *block {
        Block::Bullet(level) => Line::Bullet(level),
        Block::Numbered(level) => Line::Number(level),
        Block::NumberedFrom { level, number } => Line::NumberFrom { level, number },
        Block::Task { level, done } => Line::Task { level, done },
        _ => Line::Text,
    };
    edit.blocks().iter().map(line).collect()
}

/// Puts a document's string in its editor, with nothing to undo.
pub(crate) fn fill(edit: &mut TextEdit, marked: &str) {
    let Document { text, lines } = Document::parse(marked);
    edit.replace_text(text);
    edit.set_title_line(true);
    edit.set_blocks(lines.into_iter().map(block).collect());
}

/// The string of what an editor holds, `before` being the string it had: the lists that the edit
/// started are made first ([`document::starts`]).
///
/// They are an undo step of their own, after the typing: one undo gives the typed characters back,
/// and they stay text. So an edit that left something to redo, which only an undo does, starts none.
pub(crate) fn read(edit: &mut TextEdit, before: &str) -> String {
    if !edit.is_composing() && edit.history_len().1 == 0 {
        let starts = document::starts(&Document::parse(before).text, &edit.text, &lines(edit));
        if !starts.is_empty() {
            start(edit, &starts);
        }
    }
    Document::write(&edit.text, &lines(edit))
}

/// Called at the end of the window's view: tells the app of the lists that an edit changed with the
/// text left as it was (Tab in one, Return in an empty item, the undo of either). The renderer tells
/// of a change of the text only, which [`Host::tell_text`] hears.
pub(crate) fn tell(h: &Host) {
    let mut changed = Vec::new();
    {
        let mut told = h.told_blocks.borrow_mut();
        for (&id, edit) in h.editors.iter().filter(|(_, e)| e.has_title_line()) {
            match told.get_mut(&id) {
                Some(blocks) if blocks == edit.blocks() => {}
                Some(blocks) => {
                    *blocks = edit.blocks().to_vec();
                    changed.push((id, Document::write(&edit.text, &lines(edit))));
                }
                None => {
                    told.insert(id, edit.blocks().to_vec());
                }
            }
        }
    }
    for (id, v) in changed {
        h.tell_input(id, v);
    }
}

/// Makes items of lines, their typed marks taken away and the caret left in its text.
fn start(edit: &mut TextEdit, starts: &[document::Start]) {
    let mut selection = [edit.anchor, edit.focus];
    edit.undo_group(|e| {
        for s in starts.iter().rev() {
            let from = e.line_range(s.line).start;
            e.set_selection(from, from + s.typed);
            e.insert("");
            for at in selection.iter_mut().filter(|at| **at > from) {
                *at = from.max(at.saturating_sub(s.typed));
            }
        }
        // Downwards: an item goes on from one that is made above it, but for a number of its own.
        for s in starts {
            e.set_caret(e.line_range(s.line).start);
            e.set_block(block(s.kind));
        }
        e.set_selection(selection[0], selection[1]);
    });
}

/// The selected lines become tasks, or text again when they all are. From the title, which is no
/// item, a new task under it.
pub(crate) fn toggle_task_list(edit: &mut TextEdit) {
    let task = Block::Task { level: 0, done: false };
    if edit.line_of_byte(edit.range().1) > 0 {
        return edit.toggle_block(task);
    }
    edit.undo_group(|e| {
        let end = e.line_range(0).end;
        let under = e.text[end..].strip_prefix('\n');
        if under.is_some_and(|rest| rest.is_empty() || rest.starts_with('\n')) {
            e.set_caret(end + 1);
        } else {
            e.set_caret(end);
            e.insert("\n");
        }
        e.set_block(task);
    });
}

/// What a copy of the selection is, for any app: its lists' lines with their marks. None with
/// nothing selected.
pub(crate) fn copied(edit: &TextEdit) -> Option<String> {
    let (from, to) = edit.range();
    (from < to).then(|| document::copied(&edit.text, &lines(edit), from, to))
}

/// Readies what the monospace font lacks for a document's code: its code blocks and code marks.
pub(crate) fn prepare_code(edit: &TextEdit) {
    if edit.text.is_ascii() {
        return;
    }
    let marked = edit.marks().iter().filter(|m| m.mark == Mark::Code).map(|m| m.range());
    let blocks = edit.paragraphs().into_iter().filter(|p| p.block == Block::Code).map(|p| p.range);
    for code in marked.chain(blocks).filter_map(|range| edit.text.get(range)) {
        crate::script_fonts::prepare_mono(code);
    }
}

/// The text's style. An empty document has the title's, which its placeholder is drawn in.
pub(crate) fn text_style(ts: &TextStyle, is_empty: bool) -> rune::TextStyle {
    let style = paint::text_style(ts);
    if !is_empty {
        return style;
    }
    let (size, weight) = TITLE;
    rune::TextStyle { size, weight, line_height: style.line_height * size / style.size, ..style }
}

/// How the title and the lists look over a text of `size` points in color `ink`.
pub(crate) fn rich_style(size: f32, ink: rune::Color, dark: bool) -> RichStyle {
    let mut style = RichStyle { heading_weight: Some(TITLE.1), marker: Some(ink), ..RichStyle::default() };
    style.heading_sizes[0] = TITLE.0 / size;
    let look = theme::task_box();
    let color = |c| paint::cv(&c, dark);
    style.task = TaskStyle { fill: color(look.fill), edge: color(look.edge), done: color(look.done), check: color(look.check) };
    style
}

impl Host {
    /// A press on a task's box turns it, the caret and the focus left where they are.
    pub(crate) fn press_task(&mut self, id: NodeId, line: usize) -> bool {
        if !self.tree().takes_edits(id) {
            return false;
        }
        let is_turned = self.editors.get_mut(&id).is_some_and(|e| e.toggle_task(line));
        if is_turned {
            self.tell_text(id);
        }
        is_turned
    }

    pub(crate) fn copied_document(&self, id: NodeId) -> Option<ClipboardContent> {
        self.editors.get(&id).and_then(copied).map(ClipboardContent::new)
    }
}
