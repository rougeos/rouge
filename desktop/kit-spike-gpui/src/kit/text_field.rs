//! A single- or multi-line text field. GPUI ships no text field (Zed's editor is GPL and
//! far too large), so this is written here, starting from GPUI's own `examples/input.rs`
//! (Apache-2.0) and extended with: multiple lines with soft wrap, up/down movement,
//! accessibility (role, author id, value, SetValue action), and change callbacks.
use std::ops::Range;
use std::rc::Rc;

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, ElementId, ElementInputHandler, Entity, EntityInputHandler, FocusHandle,
    Focusable, GlobalElementId, KeyBinding, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad,
    Pixels, Point, Role, SharedString, Style, TextRun, UTF16Selection, UnderlineStyle, Window, WrappedLine, actions, div, fill,
    hsla, point, prelude::*, px, relative, rgb, rgba, size,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::agent;

actions!(
    text_field,
    [Backspace, Delete, Left, Right, Up, Down, SelectLeft, SelectRight, SelectUp, SelectDown, SelectAll, Home, End, Enter, Paste, Cut, Copy]
);

pub fn bind_keys(cx: &mut App) {
    let ctx = Some("TextField");
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, ctx),
        KeyBinding::new("delete", Delete, ctx),
        KeyBinding::new("left", Left, ctx),
        KeyBinding::new("right", Right, ctx),
        KeyBinding::new("up", Up, ctx),
        KeyBinding::new("down", Down, ctx),
        KeyBinding::new("shift-left", SelectLeft, ctx),
        KeyBinding::new("shift-right", SelectRight, ctx),
        KeyBinding::new("shift-up", SelectUp, ctx),
        KeyBinding::new("shift-down", SelectDown, ctx),
        KeyBinding::new("ctrl-a", SelectAll, ctx),
        KeyBinding::new("ctrl-v", Paste, ctx),
        KeyBinding::new("ctrl-c", Copy, ctx),
        KeyBinding::new("ctrl-x", Cut, ctx),
        KeyBinding::new("home", Home, ctx),
        KeyBinding::new("end", End, ctx),
        KeyBinding::new("enter", Enter, ctx),
    ]);
}

pub type ChangeFn = Rc<dyn Fn(&str, &mut Window, &mut App)>;

pub struct TextField {
    focus_handle: FocusHandle,
    pub content: String,
    placeholder: SharedString,
    multiline: bool,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    /// Paragraph layouts from the last paint: (byte offset of paragraph, layout, top y).
    last_layout: Vec<(usize, Rc<WrappedLine>, Pixels)>,
    last_bounds: Option<Bounds<Pixels>>,
    last_line_height: Pixels,
    is_selecting: bool,
    /// Author id exposed in the accessibility tree (AT-SPI AccessibleId).
    a11y_id: SharedString,
    label: SharedString,
    on_change: Option<ChangeFn>,
    on_submit: Option<ChangeFn>,
    debounced: Option<(std::time::Duration, ChangeFn)>,
    /// The pending debounced save. Replacing or dropping a GPUI task cancels it, so a
    /// field that goes away (component unmounted) cancels its in-flight save.
    pending_save: Option<gpui::Task<()>>,
    pub renders: u64,
}

impl TextField {
    pub fn new(cx: &mut Context<Self>, a11y_id: impl Into<SharedString>, label: impl Into<SharedString>, multiline: bool) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            content: String::new(),
            placeholder: "".into(),
            multiline,
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: vec![],
            last_bounds: None,
            last_line_height: px(20.),
            is_selecting: false,
            a11y_id: a11y_id.into(),
            label: label.into(),
            on_change: None,
            on_submit: None,
            debounced: None,
            pending_save: None,
            renders: 0,
        }
    }
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self
    }
    pub fn with_placeholder(mut self, p: impl Into<SharedString>) -> Self {
        self.placeholder = p.into();
        self
    }
    pub fn on_change(mut self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
    pub fn on_submit(mut self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(f));
        self
    }
    /// Call `f` with the text once typing pauses for `delay`.
    pub fn debounced(mut self, delay: std::time::Duration, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.debounced = Some((delay, Rc::new(f)));
        self
    }
    pub fn text(&self) -> &str {
        &self.content
    }

    /// Replace the whole value (used by the accessibility SetValue action and by agents).
    pub fn set_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.content = text.to_string();
        self.selected_range = self.content.len()..self.content.len();
        self.marked_range = None;
        self.changed(window, cx);
    }

    fn changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
        if let Some(f) = self.on_change.clone() {
            let text = self.content.clone();
            // Run after this update so the callback may read or update other entities.
            window.defer(cx, move |window, cx| f(&text, window, cx));
        }
        if let Some((delay, f)) = self.debounced.clone() {
            self.pending_save = Some(cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(delay).await;
                let _ = this.update_in(cx, |this, window, cx| {
                    let text = this.content.clone();
                    this.pending_save = None;
                    f(&text, window, cx);
                });
            }));
        }
    }

    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx)
        }
    }
    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx)
        }
    }
    fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.vertical_target(-1);
        self.move_to(target, window, cx);
    }
    fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.vertical_target(1);
        self.move_to(target, window, cx);
    }
    fn select_up(&mut self, _: &SelectUp, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.vertical_target(-1);
        self.select_to(target, window, cx);
    }
    fn select_down(&mut self, _: &SelectDown, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.vertical_target(1);
        self.select_to(target, window, cx);
    }
    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), window, cx);
    }
    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), window, cx);
    }
    fn select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
        self.select_to(self.content.len(), window, cx)
    }
    fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        let start = self.content[..self.cursor_offset()].rfind('\n').map(|i| i + 1).unwrap_or(0);
        self.move_to(start, window, cx);
    }
    fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        let c = self.cursor_offset();
        let end = self.content[c..].find('\n').map(|i| c + i).unwrap_or(self.content.len());
        self.move_to(end, window, cx);
    }
    fn enter(&mut self, _: &Enter, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.replace_text_in_range(None, "\n", window, cx);
        } else if let Some(f) = self.on_submit.clone() {
            let text = self.content.clone();
            window.defer(cx, move |window, cx| f(&text, window, cx));
        }
    }
    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.select_to(self.previous_boundary(self.cursor_offset()), window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }
    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.select_to(self.next_boundary(self.cursor_offset()), window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }
    fn on_mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.is_selecting = true;
        window.focus(&self.focus_handle, cx);
        if event.modifiers.shift {
            self.select_to(self.index_for_position(event.position), window, cx);
        } else {
            self.move_to(self.index_for_position(event.position), window, cx)
        }
    }
    fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }
    fn on_mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_selecting {
            self.select_to(self.index_for_position(event.position), window, cx);
        }
    }
    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let text = if self.multiline { text } else { text.replace('\n', " ") };
            self.replace_text_in_range(None, &text, window, cx);
        }
    }
    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(self.content[self.selected_range.clone()].to_string()));
        }
    }
    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(self.content[self.selected_range.clone()].to_string()));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }
    pub fn cursor_offset(&self) -> usize {
        if self.selection_reversed { self.selected_range.start } else { self.selected_range.end }
    }
    pub fn selected_range(&self) -> Range<usize> {
        self.selected_range.clone()
    }
    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    /// Position (relative to the text origin) of a byte offset.
    fn position_for_offset(&self, offset: usize) -> Option<Point<Pixels>> {
        let lh = self.last_line_height;
        let (start, line, top) = self.last_layout.iter().rev().find(|(start, _, _)| *start <= offset)?;
        let p = line.position_for_index(offset - start, lh)?;
        Some(point(p.x, p.y + *top))
    }

    fn index_for_position(&self, position: Point<Pixels>) -> usize {
        let Some(bounds) = self.last_bounds else { return 0 };
        let local = position - bounds.origin;
        self.index_for_local(local)
    }

    fn index_for_local(&self, local: Point<Pixels>) -> usize {
        let lh = self.last_line_height;
        if local.y < px(0.) {
            return 0;
        }
        for (start, line, top) in &self.last_layout {
            let height = line.size(lh).height.max(lh);
            if local.y < *top + height {
                let rel = point(local.x.max(px(0.)), local.y - *top);
                let ix = match line.closest_index_for_position(rel, lh) {
                    Ok(i) | Err(i) => i,
                };
                return start + ix;
            }
        }
        self.content.len()
    }

    fn vertical_target(&self, dir: i32) -> usize {
        let c = self.cursor_offset();
        let Some(p) = self.position_for_offset(c) else { return c };
        let y = p.y + self.last_line_height * (dir as f32) + self.last_line_height / 2.;
        if y < px(0.) {
            return 0;
        }
        self.index_for_local(point(p.x, y))
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8 = 0;
        let mut utf16 = 0;
        for ch in self.content.chars() {
            if utf16 >= offset {
                break;
            }
            utf16 += ch.len_utf16();
            utf8 += ch.len_utf8();
        }
        utf8
    }
    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16 = 0;
        let mut utf8 = 0;
        for ch in self.content.chars() {
            if utf8 >= offset {
                break;
            }
            utf8 += ch.len_utf8();
            utf16 += ch.len_utf16();
        }
        utf16
    }
    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }
    fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range.start)..self.offset_from_utf16(range.end)
    }
    fn previous_boundary(&self, offset: usize) -> usize {
        self.content.grapheme_indices(true).rev().find_map(|(idx, _)| (idx < offset).then_some(idx)).unwrap_or(0)
    }
    fn next_boundary(&self, offset: usize) -> usize {
        self.content.grapheme_indices(true).find_map(|(idx, _)| (idx > offset).then_some(idx)).unwrap_or(self.content.len())
    }
}

impl EntityInputHandler for TextField {
    fn text_for_range(&mut self, range_utf16: Range<usize>, actual: &mut Option<Range<usize>>, _: &mut Window, _: &mut Context<Self>) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }
    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        Some(UTF16Selection { range: self.range_to_utf16(&self.selected_range), reversed: self.selection_reversed })
    }
    fn set_selected_text_range(&mut self, range_utf16: Range<usize>, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }
    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked_range.as_ref().map(|r| self.range_to_utf16(r))
    }
    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }
    fn replace_text_in_range(&mut self, range_utf16: Option<Range<usize>>, new_text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let new_text = if self.multiline { new_text.to_string() } else { new_text.replace('\n', " ") };
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());
        self.content = self.content[0..range.start].to_owned() + &new_text + &self.content[range.end..];
        self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        self.selection_reversed = false;
        self.marked_range.take();
        self.changed(window, cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());
        self.content = self.content[0..range.start].to_owned() + new_text + &self.content[range.end..];
        self.marked_range = if new_text.is_empty() { None } else { Some(range.start..range.start + new_text.len()) };
        let start16 = self.offset_to_utf16(range.start);
        let len16 = new_text.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|s| self.range_from_utf16(&(start16 + s.start.min(len16)..start16 + s.end.min(len16))))
            .unwrap_or_else(|| range.start + new_text.len()..range.start + new_text.len());
        self.selection_reversed = false;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }
    fn bounds_for_range(&mut self, range_utf16: Range<usize>, bounds: Bounds<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range_utf16);
        let a = self.position_for_offset(range.start)?;
        let b = self.position_for_offset(range.end).unwrap_or(a);
        let lh = self.last_line_height;
        Some(Bounds::from_corners(
            point(bounds.left() + a.x.min(b.x), bounds.top() + a.y),
            point(bounds.left() + a.x.max(b.x) + px(1.), bounds.top() + b.y.max(a.y) + lh),
        ))
    }
    fn character_index_for_point(&mut self, p: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        let bounds = self.last_bounds?;
        let ix = self.index_for_local(p - bounds.origin);
        Some(self.offset_to_utf16(ix))
    }
}

struct TextElement {
    input: Entity<TextField>,
}

struct Prepaint {
    lines: Vec<(usize, Rc<WrappedLine>, Pixels)>,
    cursor: Option<PaintQuad>,
    selections: Vec<PaintQuad>,
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = Prepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&gpui::InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let input = self.input.read(cx);
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let lh = window.line_height();
        if input.multiline {
            // Height from the last layout (at least 4 lines); width is the parent's.
            let lines: f32 = input.last_layout.iter().map(|(_, l, _)| l.size(lh).height.max(lh) / lh).sum::<f32>().max(4.);
            style.size.height = (lh * lines).into();
        } else {
            style.size.height = lh.into();
        }
        (window.request_layout(style, [], cx), ())
    }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&gpui::InspectorElementId>, bounds: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) -> Prepaint {
        let input = self.input.read(cx);
        let style = window.text_style();
        let lh = window.line_height();
        let (text, color): (SharedString, _) =
            if input.content.is_empty() { (input.placeholder.clone(), hsla(0., 0., 0., 0.35)) } else { (input.content.clone().into(), style.color) };
        let run = TextRun { len: text.len(), font: style.font(), color, background_color: None, underline: None, strikethrough: None };
        let runs: Vec<TextRun> = match input.marked_range.as_ref().filter(|_| !input.content.is_empty()) {
            Some(m) => vec![
                TextRun { len: m.start, ..run.clone() },
                TextRun { len: m.end - m.start, underline: Some(UnderlineStyle { color: Some(run.color), thickness: px(1.), wavy: false }), ..run.clone() },
                TextRun { len: text.len() - m.end, ..run },
            ]
            .into_iter()
            .filter(|r| r.len > 0)
            .collect(),
            None => vec![run],
        };
        let font_size = style.font_size.to_pixels(window.rem_size());
        let wrap = if input.multiline { Some(bounds.size.width) } else { None };
        let shaped = window.text_system().shape_text(text.clone(), font_size, &runs, wrap, None).unwrap_or_default();
        // Pair each paragraph with its byte offset and top.
        let mut lines = Vec::new();
        let mut offset = 0;
        let mut top = px(0.);
        for (para, line) in text.split('\n').zip(shaped) {
            let h = line.size(lh).height.max(lh);
            lines.push((offset, Rc::new(line), top));
            offset += para.len() + 1;
            top += h;
        }
        // Use these layouts for geometry right away.
        let content_empty = input.content.is_empty();
        let selected = input.selected_range.clone();
        let cursor_off = input.cursor_offset();
        self.input.update(cx, |input, _| {
            input.last_layout = if content_empty { vec![] } else { lines.clone() };
            input.last_line_height = lh;
            input.last_bounds = Some(bounds);
        });
        let input = self.input.read(cx);
        let mut selections = vec![];
        let cursor;
        if selected.is_empty() {
            let p = input.position_for_offset(cursor_off).unwrap_or_default();
            cursor = Some(fill(Bounds::new(point(bounds.left() + p.x, bounds.top() + p.y), size(px(2.), lh)), rgb(0x2563eb)));
        } else {
            cursor = None;
            // One rectangle per visual line touched by the selection (logical-order approximation).
            for (start, line, top) in &input.last_layout {
                let end = start + line.len();
                let s = selected.start.max(*start);
                let e = selected.end.min(end);
                if s > e || (s == e && !(selected.start <= *start && selected.end > end)) {
                    continue;
                }
                let a = line.position_for_index(s - start, lh).unwrap_or_default();
                let b = line.position_for_index(e - start, lh).unwrap_or_default();
                if (a.y - b.y).abs() < px(1.) {
                    let (x0, x1) = (a.x.min(b.x), a.x.max(b.x).max(a.x.min(b.x) + px(4.)));
                    selections.push(fill(Bounds::from_corners(point(bounds.left() + x0, bounds.top() + *top + a.y), point(bounds.left() + x1, bounds.top() + *top + a.y + lh)), rgba(0x2563eb40)));
                } else {
                    selections.push(fill(Bounds::from_corners(point(bounds.left() + a.x, bounds.top() + *top + a.y), point(bounds.right(), bounds.top() + *top + a.y + lh)), rgba(0x2563eb40)));
                    selections.push(fill(Bounds::from_corners(point(bounds.left(), bounds.top() + *top + a.y + lh), point(bounds.right(), bounds.top() + *top + b.y)), rgba(0x2563eb40)));
                    selections.push(fill(Bounds::from_corners(point(bounds.left(), bounds.top() + *top + b.y), point(bounds.left() + b.x, bounds.top() + *top + b.y + lh)), rgba(0x2563eb40)));
                }
            }
        }
        Prepaint { lines, cursor, selections }
    }
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&gpui::InspectorElementId>, bounds: Bounds<Pixels>, _: &mut (), prepaint: &mut Prepaint, window: &mut Window, cx: &mut App) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(&focus_handle, ElementInputHandler::new(bounds, self.input.clone()), cx);
        for s in prepaint.selections.drain(..) {
            window.paint_quad(s);
        }
        let lh = window.line_height();
        for (_, line, top) in &prepaint.lines {
            let _ = line.paint(point(bounds.left(), bounds.top() + *top), lh, gpui::TextAlign::Left, Some(bounds), window, cx);
        }
        if focus_handle.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            window.paint_quad(cursor);
        }
    }
}

impl Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.renders += 1;
        let focused = self.focus_handle.is_focused(window);
        let id = self.a11y_id.clone();
        // Agents can set the value directly (see agent.rs), the same operation as the
        // accessibility SetValue action below.
        let entity = cx.entity();
        agent::register_set_value(window, cx, id.clone(), move |text, window, cx| {
            entity.update(cx, |this, cx| this.set_text(&text, window, cx));
        });
        let entity = cx.entity();
        agent::register_focus(window, cx, id.clone(), self.focus_handle.clone(), entity.entity_id());
        div()
            .id(ElementId::Name(id.clone()))
            .accessibility_id(id.clone())
            .role(if self.multiline { Role::MultilineTextInput } else { Role::TextInput })
            .aria_label(self.label.clone())
            .aria_value(SharedString::from(self.content.clone()))
            .aria_placeholder(self.placeholder.clone())
            .on_a11y_action(gpui::AccessibleAction::SetValue, {
                let entity = cx.entity();
                move |data, window, cx| {
                    if let Some(gpui::accesskit::ActionData::Value(v)) = data {
                        let v = v.to_string();
                        entity.update(cx, |this, cx| this.set_text(&v, window, cx));
                    }
                }
            })
            .focusable()
            .tab_stop(true)
            .key_context("TextField")
            .track_focus(&self.focus_handle(cx))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::enter))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .w_full()
            .px_3()
            .py_2()
            .rounded_lg()
            .bg(rgb(0xffffff))
            .border_1()
            .border_color(if focused { rgb(0x2563eb) } else { rgb(0xd4d4d8) })
            .child(TextElement { input: cx.entity() })
    }
}

impl Focusable for TextField {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}
