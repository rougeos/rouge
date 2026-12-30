use std::sync::{Arc, Mutex};

use alacritty_terminal::event::{Event, EventListener, WindowSize};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{Config, Osc52, Term, TermDamage, TermMode};
use alacritty_terminal::vte::ansi::{Color as AColor, NamedColor, Processor, Rgb};

use crate::engine::*;

#[derive(Default)]
struct Out {
    replies: Vec<u8>,
    clipboard: Vec<String>,
}

#[derive(Clone, Default)]
pub struct Proxy(Arc<Mutex<Out>>);

impl EventListener for Proxy {
    fn send_event(&self, event: Event) {
        let mut out = self.0.lock().unwrap();
        match event {
            Event::PtyWrite(s) => out.replies.extend(s.into_bytes()),
            Event::ClipboardStore(_, s) => out.clipboard.push(s),
            // Never the real clipboard: an empty answer at once (D435).
            Event::ClipboardLoad(_, f) => out.replies.extend(f("").into_bytes()),
            Event::ColorRequest(_, f) => out.replies.extend(f(Rgb { r: 0, g: 0, b: 0 }).into_bytes()),
            Event::TextAreaSizeRequest(f) => out.replies.extend(
                f(WindowSize { num_lines: 24, num_cols: 80, cell_width: 8, cell_height: 16 }).into_bytes(),
            ),
            _ => {}
        }
    }
}

struct Size(usize, usize);
impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.1
    }
    fn screen_lines(&self) -> usize {
        self.1
    }
    fn columns(&self) -> usize {
        self.0
    }
}

pub struct Alacritty {
    term: Term<Proxy>,
    parser: Processor,
    out: Proxy,
}

fn color(c: AColor) -> Color {
    match c {
        AColor::Named(NamedColor::Foreground | NamedColor::Background) => Color::Default,
        AColor::Named(n) => Color::Indexed(n as usize as u8),
        AColor::Indexed(i) => Color::Indexed(i),
        AColor::Spec(c) => Color::Rgb(c.r, c.g, c.b),
    }
}

impl Engine for Alacritty {
    const NAME: &'static str = "alacritty";
    fn new(cols: usize, rows: usize, scrollback: usize) -> Self {
        let config = Config { scrolling_history: scrollback, kitty_keyboard: true, osc52: Osc52::CopyPaste, ..Config::default() };
        let out = Proxy::default();
        let term = Term::new(config, &Size(cols, rows), out.clone());
        Alacritty { term, parser: Processor::new(), out }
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
        self.term.grid().history_size()
    }
    fn cursor(&mut self) -> (usize, usize) {
        let p = self.term.grid().cursor.point;
        (p.line.0 as usize, p.column.0)
    }
    fn cell(&mut self, line: isize, col: usize) -> Cell {
        let c = &self.term.grid()[Line(line as i32)][Column(col)];
        let wide = if c.flags.contains(Flags::WIDE_CHAR) {
            1
        } else if c.flags.contains(Flags::WIDE_CHAR_SPACER) {
            2
        } else {
            0
        };
        let mut text = String::new();
        if wide != 2 && c.c != '\t' && !c.flags.contains(Flags::LEADING_WIDE_CHAR_SPACER) && (c.c != ' ' || c.zerowidth().is_some()) {
            text.push(c.c);
            text.extend(c.zerowidth().into_iter().flatten());
        }
        let mut flags = 0;
        for (a, b) in [(Flags::BOLD, BOLD), (Flags::ITALIC, ITALIC), (Flags::ALL_UNDERLINES, UNDERLINE), (Flags::INVERSE, INVERSE), (Flags::STRIKEOUT, STRIKE)] {
            if c.flags.intersects(a) {
                flags |= b;
            }
        }
        Cell { text, fg: color(c.fg), bg: color(c.bg), flags, wide, link: c.hyperlink().map(|h| h.uri().to_owned()) }
    }
    fn changed(&mut self) -> Vec<usize> {
        let rows = match self.term.damage() {
            TermDamage::Full => (0..self.term.screen_lines()).collect(),
            TermDamage::Partial(it) => it.map(|d| d.line).collect(),
        };
        self.term.reset_damage();
        rows
    }
    fn frame(&mut self) -> usize {
        let rows = self.changed();
        let grid = self.term.grid();
        let mut n = 0;
        for &r in &rows {
            let row = &grid[Line(r as i32)];
            for col in 0..grid.columns() {
                let c = &row[Column(col)];
                n += 1;
                std::hint::black_box((c.c, c.fg, c.bg, c.flags));
            }
        }
        n
    }
    fn resize(&mut self, cols: usize, rows: usize) {
        self.term.resize(Size(cols, rows));
    }
    fn modes(&mut self) -> Modes {
        let m = self.term.mode();
        let mut k = 0;
        for (i, f) in [TermMode::DISAMBIGUATE_ESC_CODES, TermMode::REPORT_EVENT_TYPES, TermMode::REPORT_ALTERNATE_KEYS, TermMode::REPORT_ALL_KEYS_AS_ESC, TermMode::REPORT_ASSOCIATED_TEXT].into_iter().enumerate() {
            if m.contains(f) {
                k |= 1 << i;
            }
        }
        Modes { bracketed_paste: m.contains(TermMode::BRACKETED_PASTE), mouse: m.intersects(TermMode::MOUSE_MODE), mouse_sgr: m.contains(TermMode::SGR_MOUSE), kitty_flags: Some(k) }
    }
}
