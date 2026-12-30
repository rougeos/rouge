use std::sync::{Arc, Mutex};

use rio_vt::ansi::CursorShape;
use rio_vt::config::colors::{AnsiColor, ColorRgb, NamedColor};
use rio_vt::crosswords::grid::Dimensions;
use rio_vt::crosswords::pos::{Column, Line, Pos};
use rio_vt::crosswords::square::Wide;
use rio_vt::crosswords::style::StyleFlags;
use rio_vt::crosswords::{Crosswords, CrosswordsSize, Mode, TermDamage};
use rio_vt::event::{EventListener, RioEvent, WindowId};
use rio_vt::performer::handler::Processor;

use crate::engine::*;

#[derive(Default)]
struct Out {
    replies: Vec<u8>,
    clipboard: Vec<String>,
}

#[derive(Clone, Default)]
pub struct Proxy(Arc<Mutex<Out>>);

impl EventListener for Proxy {
    fn send_event(&self, event: RioEvent, _: WindowId) {
        let mut out = self.0.lock().unwrap();
        match event {
            RioEvent::PtyWrite(_, s) => out.replies.extend(s.into_bytes()),
            RioEvent::ClipboardStore(_, s) => out.clipboard.push(s),
            RioEvent::ClipboardLoad(_, _, f) => out.replies.extend(f("").into_bytes()),
            RioEvent::ColorRequest(_, _, f) => out.replies.extend(f(ColorRgb { r: 0, g: 0, b: 0 }).into_bytes()),
            _ => {}
        }
    }
}

pub struct Rio {
    term: Crosswords<Proxy>,
    parser: Processor,
    out: Proxy,
}

fn color(c: AnsiColor) -> Color {
    match c {
        AnsiColor::Named(NamedColor::Foreground | NamedColor::Background) => Color::Default,
        AnsiColor::Named(n) => Color::Indexed(n as usize as u8),
        AnsiColor::Indexed(i) => Color::Indexed(i),
        AnsiColor::Spec(c) => Color::Rgb(c.r, c.g, c.b),
    }
}

impl Engine for Rio {
    const NAME: &'static str = "rio";
    fn new(cols: usize, rows: usize, scrollback: usize) -> Self {
        let out = Proxy::default();
        let term = Crosswords::new(CrosswordsSize::new(cols, rows), CursorShape::Block, out.clone(), WindowId::from(0), 0, scrollback);
        Rio { term, parser: Processor::default(), out }
    }
    fn feed(&mut self, bytes: &[u8]) {
        self.parser.advance(&mut self.term, bytes);
    }
    fn take_replies(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.out.0.lock().unwrap().replies)
    }
    fn take_clipboard(&mut self) -> Vec<String> {
        std::mem::take(&mut self.out.0.lock().unwrap().clipboard)
    }
    fn history(&mut self) -> usize {
        self.term.history_size()
    }
    fn cursor(&mut self) -> (usize, usize) {
        let p = self.term.grid.cursor.pos;
        (p.row.0 as usize, p.col.0)
    }
    fn cell(&mut self, line: isize, col: usize) -> Cell {
        let pos = Pos::new(Line(line as i32), Column(col));
        let sq = self.term.grid[pos];
        let wide = match sq.wide() {
            Wide::Wide => 1,
            Wide::Spacer => 2,
            _ => 0,
        };
        let mut text: String = self.term.grid.cell_text(pos).collect();
        if wide == 2 || text == " " || text == "\0" || text == "\t" {
            text.clear();
        }
        let mut cell = Cell { text, wide, ..Cell::default() };
        if let Some(id) = sq.style_id_checked() {
            let s = self.term.grid.styles().get(id as usize).copied().unwrap_or_default();
            cell.fg = color(s.fg);
            cell.bg = color(s.bg);
            for (a, b) in [(StyleFlags::BOLD, BOLD), (StyleFlags::ITALIC, ITALIC), (StyleFlags::ALL_UNDERLINES, UNDERLINE), (StyleFlags::INVERSE, INVERSE), (StyleFlags::STRIKEOUT, STRIKE)] {
                if s.flags.intersects(a) {
                    cell.flags |= b;
                }
            }
        } else {
            // A cell that only carries a background (erased with a color).
            cell.bg = Color::Indexed(255);
            if let Some(c) = bg_only(sq) {
                cell.bg = c;
            }
        }
        cell.link = self.term.cell_hyperlink(Line(line as i32), Column(col)).map(|h| h.uri().to_owned());
        cell
    }
    fn changed(&mut self) -> Vec<usize> {
        let rows = match self.term.damage() {
            TermDamage::Full => (0..self.term.grid.screen_lines()).collect(),
            TermDamage::Partial(it) => it.map(|d| d.line).collect(),
        };
        self.term.reset_damage();
        rows
    }
    fn frame(&mut self) -> usize {
        let rows = self.changed();
        let cols = self.term.grid.columns();
        let mut n = 0;
        for &r in &rows {
            for col in 0..cols {
                let sq = self.term.grid[Pos::new(Line(r as i32), Column(col))];
                n += 1;
                let s = sq.style_id_checked().and_then(|id| self.term.grid.styles().get(id as usize));
                std::hint::black_box((sq.c(), s));
            }
        }
        n
    }
    fn resize(&mut self, cols: usize, rows: usize) {
        self.term.resize(CrosswordsSize::new(cols, rows));
    }
    fn compress(&mut self) -> bool {
        while self.term.compress_history(None) {}
        true
    }
    fn modes(&mut self) -> Modes {
        let m = self.term.mode();
        let mut k = 0;
        for (i, f) in [Mode::DISAMBIGUATE_ESC_CODES, Mode::REPORT_EVENT_TYPES, Mode::REPORT_ALTERNATE_KEYS, Mode::REPORT_ALL_KEYS_AS_ESC, Mode::REPORT_ASSOCIATED_TEXT].into_iter().enumerate() {
            if m.contains(f) {
                k |= 1 << i;
            }
        }
        Modes { bracketed_paste: m.contains(Mode::BRACKETED_PASTE), mouse: m.intersects(Mode::MOUSE_MODE), mouse_sgr: m.contains(Mode::SGR_MOUSE), kitty_flags: Some(k) }
    }
}

fn bg_only(sq: rio_vt::crosswords::square::Square) -> Option<Color> {
    use rio_vt::crosswords::square::ContentTag;
    match sq.content_tag() {
        ContentTag::BgPalette => Some(Color::Indexed(sq.bg_palette_index())),
        ContentTag::BgRgb => {
            let (r, g, b) = sq.bg_rgb();
            Some(Color::Rgb(r, g, b))
        }
        ContentTag::Codepoint => None,
    }
}
